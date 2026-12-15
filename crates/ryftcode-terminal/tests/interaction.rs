#![cfg(windows)]

use std::{
    thread,
    time::{Duration, Instant},
};

use ryftcode_terminal::{Command, GridSize, Hit, ProcessState, Screen, Session, default_shell};

fn until<T>(mut check: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        if let Some(value) = check() {
            return value;
        }
        assert!(Instant::now() < deadline, "interaction check timed out");
        thread::sleep(Duration::from_millis(10));
    }
}

fn rows(screen: &Screen) -> Vec<String> {
    let height = screen
        .cells
        .iter()
        .map(|cell| cell.row + 1)
        .max()
        .unwrap_or(0);
    let mut rows = vec![String::new(); height];
    for cell in &screen.cells {
        let row = &mut rows[cell.row];
        let width = row.chars().count();
        row.extend(std::iter::repeat_n(' ', cell.column.saturating_sub(width)));
        row.push_str(&cell.text);
    }
    rows
}

#[test]
#[ignore = "requires an installed and authenticated RYFTCODE_G0_CODEX"]
fn installed_codex_interactive_transport() {
    let program = std::env::var_os("RYFTCODE_G0_CODEX").expect("installed Codex path");
    let args = [
        "-c",
        "check_for_update_on_startup=false",
        "--sandbox",
        "read-only",
        "--ask-for-approval",
        "never",
        "--no-alt-screen",
    ]
    .map(str::to_owned)
    .to_vec();
    let (codex, _) = Session::start(program.into(), args, GridSize::new(104, 32, 9, 18))
        .expect("start Codex through RyftCode's ConPTY");
    let other = shell();
    let mut startup = None;
    let deadline = Instant::now() + Duration::from_secs(15);
    while Instant::now() < deadline {
        let screen = codex.screen().unwrap_or_default();
        let grid = rows(&screen).join("\n").to_ascii_lowercase();
        let signals = [
            "openai codex",
            "for shortcuts",
            "cursor position",
            "device attributes",
            "not a terminal",
            "access is denied",
            "permission denied",
            "unsupported",
            "panicked",
            "error:",
            "trust",
            "sandbox",
            "select",
            "press enter",
        ];
        if grid.contains("openai codex") {
            break;
        }
        startup = Some((
            screen.cells.len(),
            signals.map(|text| (text, grid.contains(text))),
        ));
        if codex.state().is_some_and(|state| !state.active()) {
            break;
        }
        thread::sleep(Duration::from_millis(50));
    }
    assert!(
        contains(&codex, "OpenAI Codex"),
        "Codex TUI header unavailable: {:?}; cell count and known TUI signals: {startup:?}",
        codex.state()
    );
    eprintln!("Codex TUI header reached the Alacritty grid");
    until(|| contains(&other, "PS ").then_some(()));

    codex
        .send(Command::Input("g0-prueba-é".as_bytes().to_vec()))
        .expect("queue unsubmitted text");
    until(|| contains(&codex, "g0-prueba-é").then_some(()));
    assert!(!contains(&other, "g0-prueba-é"));
    codex
        .send(Command::Input(b"\x1b[DX".to_vec()))
        .expect("queue left arrow and insert");
    until(|| contains(&codex, "g0-prueba-Xé").then_some(()));
    eprintln!("Unsubmitted UTF-8 input, insertion at cursor and session isolation passed");

    codex
        .send(Command::Resize(GridSize::new(68, 23, 9, 18)))
        .expect("queue resize");
    codex
        .send(Command::Input(b"Y".to_vec()))
        .expect("queue input after resize");
    until(|| {
        codex.screen().filter(|screen| {
            screen
                .cells
                .iter()
                .all(|cell| cell.row < 23 && cell.column < 68)
                && rows(screen).iter().any(|row| row.contains("g0-prueba-XYé"))
        })
    });
    eprintln!("Resized grid received new input");

    codex.send(Command::Input(vec![3])).expect("queue Ctrl+C");
    let interrupted = until(|| {
        let screen = codex.screen()?;
        let lines = rows(&screen);
        let draft = lines.iter().any(|line| line.contains("g0-prueba-XYé"));
        let warning = lines.iter().any(|line| line.contains("Ctrl+C again"));
        (!draft || warning).then_some(draft)
    });
    assert!(codex.state().is_some_and(|state| state.active()));
    eprintln!("Ctrl+C changed the real Codex TUI without stopping the session");
    if interrupted {
        codex
            .send(Command::Input(vec![21]))
            .expect("clear the input before /exit");
        until(|| {
            let screen = codex.screen()?;
            rows(&screen)
                .iter()
                .all(|line| !line.contains("g0-prueba-XYé"))
                .then_some(())
        });
    }
    codex
        .send(Command::Input(b"/exit".to_vec()))
        .expect("type the local /exit TUI command");
    until(|| contains(&codex, "/exit").then_some(()));
    codex
        .send(Command::Input(b"\r".to_vec()))
        .expect("confirm the visible local /exit command");
    assert_eq!(wait_exit(&codex), ProcessState::Exited(Some(0)));
    assert!(other.state().is_some_and(|state| state.active()));
    other.stop();
    assert_eq!(wait_exit(&other), ProcessState::Stopped);
    eprintln!("Both independent child sessions cleaned up");
}

fn contains(session: &Session, marker: &str) -> bool {
    session
        .screen()
        .is_some_and(|screen| rows(&screen).iter().any(|row| row.contains(marker)))
}

fn shell_command(script: &str) -> Session {
    Session::start(
        default_shell().expect("Windows PowerShell path"),
        vec![
            "-NoLogo".into(),
            "-NoProfile".into(),
            "-Command".into(),
            script.into(),
        ],
        GridSize::new(100, 32, 9, 18),
    )
    .expect("worker starts")
    .0
}

fn shell() -> Session {
    Session::start(
        default_shell().expect("Windows PowerShell path"),
        vec!["-NoLogo".into(), "-NoProfile".into()],
        GridSize::new(100, 32, 9, 18),
    )
    .expect("worker starts")
    .0
}

fn wait_exit(session: &Session) -> ProcessState {
    until(|| session.state().filter(|state| !state.active()))
}

#[test]
#[ignore = "requires RYFTCODE_G0_PYTHON with a Windows Python executable"]
fn native_vt_composer_recovers_after_consecutive_interrupts() {
    if let Some(trace) = std::env::var_os("RYFTCODE_INPUT_TRACE") {
        ryftcode_terminal::input_trace::start(std::path::Path::new(&trace))
            .expect("open the optional local diagnostic trace");
    }
    let python = std::env::var_os("RYFTCODE_G0_PYTHON").expect("Windows Python executable");
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/native-vt-interrupt.py");
    let (client, _) = Session::start(
        python.into(),
        vec!["-I".into(), fixture.to_string_lossy().into_owned()],
        GridSize::new(100, 32, 9, 18),
    )
    .expect("start interruptible VT client");
    let other = shell();
    let get_pid = |session: &Session| {
        until(|| match session.state() {
            Some(ProcessState::Running(pid)) => Some(pid),
            _ => None,
        })
    };
    let client_pid = get_pid(&client);
    let other_pid = get_pid(&other);
    assert_ne!(client_pid, other_pid);
    until(|| contains(&client, &format!("VT-READY pid={client_pid}")).then_some(()));
    until(|| contains(&other, "PS ").then_some(()));

    let type_text = |session: &Session, text: &str| {
        session
            .send(Command::Input(text.as_bytes().to_vec()))
            .expect("queue text");
    };
    let submit_draft = |text: &str| {
        type_text(&client, text);
        type_text(&client, "\r");
        let hex: String = text.bytes().map(|byte| format!("{byte:02x}")).collect();
        let marker = format!("VT-COMPOSER-{hex}");
        until(|| contains(&client, &marker).then_some(()));
        assert!(!contains(&other, &marker));
    };
    submit_draft("before");
    for (round, draft) in [(1, "después"), (2, "日本語")] {
        type_text(&client, "run\r");
        until(|| {
            (contains(&client, "VT-ACTIVE")
                && client
                    .screen()
                    .is_some_and(|screen| screen.modes.application_cursor))
            .then_some(())
        });
        client.interrupt().expect("queue Ctrl+C");
        until(|| contains(&client, &format!("VT-ETX-{round}")).then_some(()));
        assert_eq!(client.state(), Some(ProcessState::Running(client_pid)));
        assert_eq!(other.state(), Some(ProcessState::Running(other_pid)));
        assert!(
            !client
                .screen()
                .expect("composer grid")
                .modes
                .application_cursor
        );
        submit_draft(draft);
    }
    type_text(&other, "'NEIGHBOR' + '-STILL-ALIVE'\r");
    until(|| contains(&other, "NEIGHBOR-STILL-ALIVE").then_some(()));
    assert!(!contains(&client, "NEIGHBOR-STILL-ALIVE"));
    type_text(&client, "exit\r");
    assert_eq!(wait_exit(&client), ProcessState::Exited(Some(0)));
    assert_eq!(other.state(), Some(ProcessState::Running(other_pid)));
    other.stop();
    assert_eq!(wait_exit(&other), ProcessState::Stopped);
    eprintln!("Two ETX deliveries, three exact drafts, stable PIDs and clean teardown verified");
}

#[test]
fn paste_normalizes_multiline_input_for_a_real_conpty_child() {
    let session = shell();
    until(|| contains(&session, "PS ").then_some(()));
    session
        .send(Command::Paste(
            "'MULTI' + '-LEFT'\n'MULTI' + '-RIGHT'\n".into(),
        ))
        .expect("paste queues");
    until(|| (contains(&session, "MULTI-LEFT") && contains(&session, "MULTI-RIGHT")).then_some(()));
    session.stop();
    assert_eq!(wait_exit(&session), ProcessState::Stopped);
}

#[test]
fn selection_remains_available_after_a_completed_process() {
    let session = shell_command(
        "[Console]::Out.WriteLine('select-left'); [Console]::Out.WriteLine('select-right')",
    );
    assert_eq!(wait_exit(&session), ProcessState::Exited(Some(0)));
    let screen = session.screen().expect("final grid");
    let start = rows(&screen)
        .iter()
        .position(|row| row.contains("select-left"))
        .expect("left selection row");
    let end = rows(&screen)
        .iter()
        .position(|row| row.contains("select-right"))
        .expect("right selection row");
    session
        .send(Command::Select(
            Hit {
                row: start as u16,
                column: 0,
                right_half: false,
            },
            true,
        ))
        .expect("selection start after exit");
    session
        .send(Command::Select(
            Hit {
                row: end as u16,
                column: 12,
                right_half: false,
            },
            false,
        ))
        .expect("selection end after exit");
    let selected = until(|| session.selection());
    assert!(selected.contains("select-left"));
    assert!(selected.contains("select-right"));
}

#[test]
#[ignore = "requires RYFTCODE_G0_PYTHON with a Windows Python executable"]
fn native_vt_client_receives_bracketed_paste_and_mouse() {
    let python = std::env::var_os("RYFTCODE_G0_PYTHON").expect("Windows Python executable");
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/native-vt-input.py");
    let (session, _) = Session::start(
        python.into(),
        vec!["-I".into(), fixture.to_string_lossy().into_owned()],
        GridSize::new(150, 32, 9, 18),
    )
    .expect("start native VT client");
    until(|| contains(&session, "VT-INPUT-READY").then_some(()));
    let modes = session.screen().expect("native VT grid").modes;
    assert!(modes.bracketed_paste, "ConPTY did not forward DECSET 2004");
    assert!(
        modes.mouse_drag && modes.sgr_mouse,
        "ConPTY did not forward mouse modes"
    );
    session
        .send(Command::Paste("日本語\n第二行".into()))
        .expect("queue multiline paste");
    for (column, code, release) in [(2, 0, false), (3, 32, false), (3, 0, true)] {
        let hit = Hit {
            row: 1,
            column,
            right_half: false,
        };
        session
            .send(Command::Input(hit.mouse_report(
                code,
                release,
                modes.sgr_mouse,
            )))
            .expect("queue mouse event");
    }
    session
        .send(Command::Input(b"VT-END!".to_vec()))
        .expect("finish VT probe");
    assert_eq!(wait_exit(&session), ProcessState::Exited(Some(0)));
    let grid = rows(&session.screen().expect("final grid"));
    let actual = grid
        .iter()
        .filter_map(|row| row.strip_prefix("VT-INPUT-"))
        .find(|row| *row != "READY")
        .expect("native VT client returned received bytes");
    let expected = "\x1b[200~日本語\n第二行\x1b[201~\x1b[<0;3;2M\x1b[<32;4;2M\x1b[<0;4;2mVT-END!";
    let hex: String = expected.bytes().map(|byte| format!("{byte:02x}")).collect();
    assert_eq!(actual, hex);
    eprintln!(
        "Native VT client verified {} exact bytes of bracketed paste and SGR mouse input",
        expected.len()
    );
}
