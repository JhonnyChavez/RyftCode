//! Opt-in G0 workload and QPC markers. ETW records the display events separately.

use std::{
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{App, Window};
use ryftcode_terminal::{Command, GridSize, ProcessState, Session, default_shell};
use windows_sys::Win32::System::Performance::QueryPerformanceCounter;

const PROMPT: &str = "RYFTCODE-G0> ";
const WORKLOAD: &[u8] = b"for($i=0;$i -lt 360;$i++){[Console]::WriteLine(('G0 frame {0:D3}   cafe   0123456789' -f $i)); Start-Sleep -Milliseconds 15}; 'RYFT'+'CODE-LOAD-DONE'\r";

#[derive(Clone, Copy)]
pub(super) struct Mode {
    pub count: usize,
    pub keyboard: bool,
}

pub(super) fn prompt_args() -> [String; 3] {
    [
        "-NoExit".into(),
        "-Command".into(),
        format!("function prompt {{ '{PROMPT}' }}"),
    ]
}

fn phase(name: &str, start: Instant) {
    let mut qpc = 0;
    // QueryPerformanceCounter writes a system-wide monotonic timestamp into qpc.
    if unsafe { QueryPerformanceCounter(&mut qpc) } != 0 {
        println!(
            "G0_PHASE {name} qpc={qpc} elapsed_ms={:.1}",
            start.elapsed().as_secs_f64() * 1000.
        );
    }
}

fn contains(session: &Session, marker: &str) -> bool {
    session.screen().is_some_and(|screen| {
        screen
            .cells
            .iter()
            .map(|cell| cell.text.as_str())
            .collect::<String>()
            .contains(marker)
    })
}

pub(super) fn observe(
    window: &mut Window,
    cx: &App,
    visible: Vec<Rc<Session>>,
    start: Instant,
    mode: Mode,
) {
    window.on_next_frame(move |window, _| {
        phase("first_callback", start);
        println!(
            "G0_GEOMETRY scale={} viewport={:?} client={:?}",
            window.scale_factor(),
            window.viewport_size(),
            super::native_client_size(window)
        );
    });
    let timer = cx.background_executor().clone();
    window
        .spawn(cx, async move |cx| {
            let mut sessions = visible.clone();
            for _ in 2..mode.count {
                let session = default_shell().and_then(|program| {
                    let mut args = vec!["-NoProfile".into()];
                    args.extend(prompt_args());
                    Session::start(program, args, GridSize::new(80, 24, 9, 18))
                });
                match session {
                    Ok((session, _changes)) => sessions.push(Rc::new(session)),
                    Err(error) => {
                        eprintln!("G0_SESSION_START {error}");
                        break;
                    }
                }
            }
            let deadline = Instant::now() + Duration::from_secs(18);
            let mut ready = false;
            let mut challenge_sent = false;
            while sessions.len() == mode.count && Instant::now() < deadline {
                let pids: Vec<_> = sessions
                    .iter()
                    .filter_map(|session| match session.state() {
                        Some(ProcessState::Running(pid)) => Some(pid),
                        _ => None,
                    })
                    .collect();
                if !challenge_sent
                    && pids.len() == sessions.len()
                    && sessions
                        .iter()
                        .all(|session| contains(session, PROMPT.trim_end()))
                {
                    phase("prompts", start);
                    challenge_sent = sessions.iter().all(|session| {
                        session
                            .send(Command::Input(b"'RYFT'+'CODE-INPUT-READY'\r".to_vec()))
                            .is_ok()
                    });
                    if !challenge_sent {
                        break;
                    }
                }
                if challenge_sent
                    && sessions
                        .iter()
                        .all(|session| contains(session, "RYFTCODE-INPUT-READY"))
                {
                    phase("interactive", start);
                    println!(
                        "G0_PROCESSES count={} pids={}",
                        mode.count,
                        pids.iter()
                            .map(u32::to_string)
                            .collect::<Vec<_>>()
                            .join(",")
                    );
                    ready = true;
                    break;
                }
                timer.timer(Duration::from_millis(20)).await;
            }
            let mut workload_completed = true;
            if ready {
                timer.timer(Duration::from_secs(6)).await;
                if mode.keyboard {
                    phase("keyboard", start);
                    timer.timer(Duration::from_secs(25)).await;
                    phase("keyboard_end", start);
                } else if mode.count != 0 {
                    phase("load", start);
                    workload_completed = sessions
                        .iter()
                        .all(|session| session.send(Command::Input(WORKLOAD.to_vec())).is_ok());
                    let deadline = Instant::now() + Duration::from_secs(12);
                    if workload_completed {
                        workload_completed = loop {
                            if sessions
                                .iter()
                                .all(|session| contains(session, "RYFTCODE-LOAD-DONE"))
                            {
                                break true;
                            }
                            if Instant::now() >= deadline {
                                break false;
                            }
                            timer.timer(Duration::from_millis(100)).await;
                        };
                    }
                    phase("load_end", start);
                }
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
                    println!(
                        "G0_MEASURE_DONE ready={ready} workload_completed={workload_completed}"
                    );
                    let _ = cx.update(|window, app| {
                        window.remove_window();
                        app.quit();
                    });
                    return;
                }
                timer.timer(Duration::from_millis(20)).await;
            }
            eprintln!("G0_MEASURE_CLOSE_TIMEOUT");
        })
        .detach();
}
