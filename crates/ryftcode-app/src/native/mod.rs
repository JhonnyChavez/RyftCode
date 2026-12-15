use std::{
    borrow::Cow,
    cell::Cell,
    path::PathBuf,
    sync::{OnceLock, mpsc::SyncSender},
    time::Instant,
};

use gpui::{
    App, AppContext, Application, Bounds, TitlebarOptions, Window, WindowBounds, WindowOptions, px,
    size,
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows_sys::Win32::{Foundation::RECT, UI::WindowsAndMessaging::GetClientRect};
use windows_sys::Win32::{
    Graphics::Dwm::{DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute},
    UI::HiDpi::GetDpiForWindow,
};

mod form;
mod measure;
mod pane;
mod sessions;
mod smoke;
mod theme;
mod titlebar;
mod workspace;

use workspace::Workspace;

enum Probe {
    ShellFixture(PathBuf),
    Foundation(PathBuf),
    Preview(PathBuf, Preview),
    Codex { program: PathBuf, smoke: bool },
}

#[derive(Clone, Copy)]
enum Preview {
    Single,
    Horizontal,
    Vertical,
    Three,
    Tabs,
    Collapsed,
}

impl Preview {
    fn parse(value: &str) -> Option<Self> {
        Some(match value {
            "single" => Self::Single,
            "horizontal" => Self::Horizontal,
            "vertical" => Self::Vertical,
            "three" => Self::Three,
            "tabs" => Self::Tabs,
            "collapsed" => Self::Collapsed,
            _ => return None,
        })
    }
}

fn native_client_size(window: &Window) -> Option<(i32, i32)> {
    let RawWindowHandle::Win32(native) = HasWindowHandle::window_handle(window).ok()?.as_raw()
    else {
        return None;
    };
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    // GPUI owns this HWND throughout the render. GetClientRect writes to a valid RECT.
    let status = unsafe { GetClientRect(native.hwnd.get() as _, &mut rect) };
    (status != 0 && rect.right > 0 && rect.bottom > 0).then_some((rect.right, rect.bottom))
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct WindowGeometry {
    client_px: Option<(i32, i32)>,
    frame_px: Option<[i32; 4]>,
    dpi: u32,
    scale: f32,
    viewport: gpui::Size<gpui::Pixels>,
    status: Bounds<gpui::Pixels>,
}

thread_local! {
    static LAST_GEOMETRY: Cell<Option<WindowGeometry>> = const { Cell::new(None) };
}

static GEOMETRY_SENDER: OnceLock<SyncSender<WindowGeometry>> = OnceLock::new();

fn start_geometry_trace() {
    let (sender, receiver) = std::sync::mpsc::sync_channel::<WindowGeometry>(32);
    let worker = std::thread::Builder::new()
        .name("ryftcode-geometry".into())
        .spawn(move || {
            while let Ok(sample) = receiver.recv() {
                eprintln!(
                    "G2_WINDOW_GEOMETRY client_px={:?} frame_px={:?} dpi={} scale={} viewport={:?} status={:?}",
                    sample.client_px, sample.frame_px, sample.dpi, sample.scale, sample.viewport, sample.status,
                );
            }
        });
    if worker.is_ok() {
        let _ = GEOMETRY_SENDER.set(sender);
    }
}

fn geometry_tracing() -> bool {
    GEOMETRY_SENDER.get().is_some()
}

fn trace_status_bounds(status: Bounds<gpui::Pixels>, window: &Window) {
    let Some(sender) = GEOMETRY_SENDER.get() else {
        return;
    };
    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return;
    };
    let RawWindowHandle::Win32(native) = handle.as_raw() else {
        return;
    };
    let hwnd = native.hwnd.get() as _;
    let mut frame = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    // The window handle is borrowed and the buffer is a live RECT of the supplied size.
    let (dpi, frame_result) = unsafe {
        (
            GetDpiForWindow(hwnd),
            DwmGetWindowAttribute(
                hwnd,
                DWMWA_EXTENDED_FRAME_BOUNDS as u32,
                (&mut frame as *mut RECT).cast(),
                std::mem::size_of::<RECT>() as u32,
            ),
        )
    };
    let sample = WindowGeometry {
        client_px: native_client_size(window),
        frame_px: (frame_result >= 0).then_some([frame.left, frame.top, frame.right, frame.bottom]),
        dpi,
        scale: window.scale_factor(),
        viewport: window.viewport_size(),
        status,
    };
    LAST_GEOMETRY.with(|last| {
        if last.get() != Some(sample) && sender.try_send(sample).is_ok() {
            last.set(Some(sample));
        }
    });
}

pub fn run() {
    let start = Instant::now();
    if std::env::var_os("RYFTCODE_WINDOW_GEOMETRY").as_deref() == Some("1".as_ref()) {
        start_geometry_trace();
    }
    if let Some(path) = std::env::var_os("RYFTCODE_INPUT_TRACE")
        && let Err(error) = ryftcode_terminal::input_trace::start(PathBuf::from(path).as_path())
    {
        eprintln!("Input trace unavailable: {error}");
    }
    let smoke_mode = std::env::args_os().nth(1);
    let foundation = smoke_mode.as_deref() == Some("--g1-smoke".as_ref());
    let preview = if smoke_mode.as_deref() == Some("--g1-ui-preview".as_ref()) {
        let mut values = std::env::args_os().skip(2);
        match values
            .next()
            .and_then(|value| Preview::parse(value.to_str()?))
        {
            Some(mode) if values.next().is_none() => Some(mode),
            _ => {
                eprintln!(
                    "Usage: ryftcode --g1-ui-preview <single|horizontal|vertical|three|tabs|collapsed>"
                );
                std::process::exit(2);
            }
        }
    } else {
        None
    };
    let fixture = if foundation
        || preview.is_some()
        || smoke_mode.as_deref() == Some("--g0-smoke".as_ref())
    {
        match std::env::current_dir().and_then(|cwd| {
            let path = cwd.join("tests/fixtures/terminal-fixture.ps1");
            std::fs::metadata(&path)?;
            Ok(path)
        }) {
            Ok(path) => Some(path),
            Err(error) => {
                eprintln!("G0 fixture unavailable: {error}");
                std::process::exit(1);
            }
        }
    } else {
        None
    };
    let mut args = std::env::args_os().skip(1);
    let option = args.next();
    let measurement = if option.as_deref() == Some("--g0-measure".as_ref()) {
        let count = args
            .next()
            .and_then(|arg| arg.to_str()?.parse::<usize>().ok());
        let input = args.next();
        let keyboard = input.as_deref() == Some("--keyboard".as_ref());
        match count {
            Some(count @ (0 | 2 | 4 | 8 | 20))
                if (input.is_none() || (keyboard && count != 0)) && args.next().is_none() =>
            {
                Some(measure::Mode { count, keyboard })
            }
            _ => {
                eprintln!("Usage: ryftcode --g0-measure <0|2|4|8|20> [--keyboard]");
                std::process::exit(2);
            }
        }
    } else {
        None
    };
    let codex_smoke = option.as_deref() == Some("--g0-codex-smoke".as_ref());
    let codex = if codex_smoke || option.as_deref() == Some("--g0-codex".as_ref()) {
        match args.next().map(PathBuf::from) {
            Some(path) if path.is_absolute() && path.is_file() && args.next().is_none() => {
                Some(Probe::Codex {
                    program: path,
                    smoke: codex_smoke,
                })
            }
            _ => {
                eprintln!("Usage: ryftcode --g0-codex <absolute path to codex.exe>");
                std::process::exit(2);
            }
        }
    } else {
        None
    };
    Application::new()
        .with_assets(theme::BrandAssets)
        .run(move |cx: &mut App| {
            for (label, bytes) in [
                (
                    "Azeret Mono",
                    include_bytes!("../../../../assets/fonts/AzeretMono.ttf").as_slice(),
                ),
                (
                    "Inter",
                    include_bytes!("../../../../assets/fonts/Inter.ttf").as_slice(),
                ),
            ] {
                if let Err(error) = cx.text_system().add_fonts(vec![Cow::Borrowed(bytes)]) {
                    eprintln!("{label} font registration failed: {error}");
                }
            }
            let names = cx.text_system().all_font_names();
            let font = |name, fallback| {
                if names.iter().any(|available| available == name) {
                    name
                } else {
                    fallback
                }
            };
            let ui_font = font("Inter", "Segoe UI");
            let terminal_font = font("Azeret Mono", "Consolas");
            let preferred_size = size(px(1440.), px(900.));
            let initial_size = cx.primary_display().map_or(preferred_size, |display| {
                let monitor = display.bounds().size;
                preferred_size.min(&size(
                    (monitor.width - px(32.)).max(px(1.)),
                    (monitor.height - px(96.)).max(px(1.)),
                ))
            });
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    initial_size,
                    cx,
                ))),
                window_min_size: Some(size(px(900.), px(600.)).min(&initial_size)),
                titlebar: Some(TitlebarOptions {
                    title: Some("RyftCode".into()),
                    appears_transparent: titlebar::unified_enabled(),
                    ..Default::default()
                }),
                ..Default::default()
            };
            if let Err(error) = cx.open_window(options, |window, cx| {
                cx.new(|cx| {
                    Workspace::new(
                        window,
                        cx,
                        ui_font,
                        terminal_font,
                        fixture
                            .map(|path| match preview {
                                Some(mode) => Probe::Preview(path, mode),
                                None if foundation => Probe::Foundation(path),
                                None => Probe::ShellFixture(path),
                            })
                            .or(codex),
                        start,
                        measurement,
                    )
                })
            }) {
                eprintln!("RyftCode window creation failed: {error}");
                cx.quit();
                return;
            }
            cx.activate(true);
        });
}
