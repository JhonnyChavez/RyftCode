use std::{
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{App, Window};
use ryftcode_terminal::{ProcessState, Session};

use super::native_client_size;

pub(super) fn observe(
    window: &mut Window,
    cx: &App,
    sessions: Vec<Rc<Session>>,
    start: Instant,
    fonts: (&'static str, &'static str),
    markers: Vec<&'static str>,
) {
    let (ui_font, terminal_font) = fonts;
    window.on_next_frame(move |window, _| {
        println!(
            "G0_FRAME elapsed_ms={:.1} scale={} viewport_logical={:?} client_physical={:?} ui_font={ui_font:?} terminal_font={terminal_font:?} gpu={:?}",
            start.elapsed().as_secs_f64() * 1000.,
            window.scale_factor(),
            window.viewport_size(),
            native_client_size(window),
            window.gpu_specs(),
        );
    });
    let executor = cx.background_executor().clone();
    window
        .spawn(cx, async move |cx| {
            let deadline = Instant::now() + Duration::from_secs(12);
            let mut ready = false;
            while sessions.len() == markers.len() && Instant::now() < deadline {
                let pids: Vec<_> = sessions
                    .iter()
                    .filter_map(|session| {
                        if let Some(ProcessState::Running(pid)) = session.state() {
                            Some(pid)
                        } else {
                            None
                        }
                    })
                    .collect();
                if pids.len() == markers.len()
                    && pids
                        .iter()
                        .enumerate()
                        .all(|(index, pid)| !pids[..index].contains(pid))
                    && sessions.iter().zip(&markers).all(|(session, marker)| {
                        session.screen().is_some_and(|screen| {
                            screen
                                .cells
                                .iter()
                                .map(|cell| cell.text.as_str())
                                .collect::<String>()
                                .contains(*marker)
                        })
                    })
                {
                    ready = true;
                    println!(
                        "G0_READY elapsed_ms={:.1} pids={}",
                        start.elapsed().as_secs_f64() * 1000.,
                        pids.iter()
                            .map(u32::to_string)
                            .collect::<Vec<_>>()
                            .join(",")
                    );
                    executor.timer(Duration::from_secs(12)).await;
                    break;
                }
                executor.timer(Duration::from_millis(20)).await;
            }
            for session in &sessions {
                session.stop();
            }
            let deadline = Instant::now() + Duration::from_secs(5);
            while Instant::now() < deadline {
                if sessions
                    .iter()
                    .all(|session| session.state().is_some_and(|state| !state.active()))
                {
                    println!("G0_CLOSED ready={ready}");
                    let _ = cx.update(|window, app| {
                        window.remove_window();
                        app.quit();
                    });
                    return;
                }
                executor.timer(Duration::from_millis(20)).await;
            }
            eprintln!("G0_CLOSE_TIMEOUT");
        })
        .detach();
}
