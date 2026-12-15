#![cfg(windows)]

use std::{
    collections::BTreeSet,
    path::PathBuf,
    thread,
    time::{Duration, Instant},
};

use ryftcode_terminal::{
    Command, GridSize, ProcessState, Screen, SearchDirection, SearchState, SendError, Session,
    SessionEvent, default_shell,
};

fn until<T>(mut check: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        if let Some(value) = check() {
            return value;
        }
        assert!(Instant::now() < deadline, "ConPTY check timed out");
        thread::sleep(Duration::from_millis(10));
    }
}

fn rows(screen: &Screen) -> Vec<String> {
    let mut rows = vec![String::new(); 100];
    for cell in &screen.cells {
        let row = &mut rows[cell.row];
        let width = row.chars().count();
        row.extend(std::iter::repeat_n(' ', cell.column.saturating_sub(width)));
        row.push_str(&cell.text);
    }
    rows
}

fn contains(session: &Session, marker: &str) -> bool {
    session
        .screen()
        .is_some_and(|screen| rows(&screen).iter().any(|row| row.contains(marker)))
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

fn send(session: &Session, line: &str) {
    session
        .send(Command::Input(line.as_bytes().to_vec()))
        .expect("queued input");
}

fn wait_status(session: &Session) -> ProcessState {
    until(|| session.state().filter(|state| !state.active()))
}

#[test]
fn independent_powershells_resize_and_receive_concurrent_commands() {
    let left = shell();
    let right = shell();
    let pid = |session: &Session| {
        until(|| match session.state()? {
            ProcessState::Running(pid) => Some(pid),
            ProcessState::Failed { stage, error } => panic!("{stage}: {error}"),
            _ => None,
        })
    };
    assert_ne!(pid(&left), pid(&right));
    until(|| (contains(&left, "PS ") && contains(&right, "PS ")).then_some(()));
    left.send(Command::Resize(GridSize::new(93, 32, 9, 18)))
        .expect("queue resize");
    right
        .send(Command::Resize(GridSize::new(107, 32, 9, 18)))
        .expect("queue resize");
    send(&left, "'L' + 'EFT:' + [Console]::WindowWidth\r");
    send(&right, "'R' + 'IGHT:' + [Console]::WindowWidth\r");
    until(|| (contains(&left, "LEFT:93") && contains(&right, "RIGHT:107")).then_some(()));
    assert!(!contains(&left, "RIGHT:107"));
    assert!(!contains(&right, "LEFT:93"));
    send(&left, "exit 7\r");
    assert_eq!(wait_status(&left), ProcessState::Exited(Some(7)));
    right.stop();
    assert_eq!(wait_status(&right), ProcessState::Stopped);
}

#[test]
fn fixture_reaches_the_grid_and_worker_reports_its_exit() {
    let session = fixture(12);
    assert_eq!(wait_status(&session), ProcessState::Exited(Some(0)));
    assert!(contains(&session, "fixture-complete"));
    assert!(contains(&session, "stress:000012"));
    assert!(contains(&session, "returned-from-alternate-screen"));
    let screen = session.screen().expect("final grid is available");
    assert!(!screen.modes.alternate_screen);
    let text: String = screen.cells.iter().map(|cell| cell.text.as_str()).collect();
    for expected in ["café", "漢字", "😀", "┌─┬─┐"] {
        assert!(text.contains(expected), "missing ConPTY text {expected:?}");
    }
    assert!(
        screen
            .cells
            .iter()
            .any(|cell| cell.foreground == 0xff5722 && cell.text == "t")
    );
}

fn fixture(lines: usize) -> Session {
    fixture_with_history(lines, 10_000)
}

fn fixture_with_history(lines: usize, history: usize) -> Session {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/terminal-fixture.ps1");
    let (session, _changes) = Session::start_in_with_history(
        default_shell().expect("Windows PowerShell path"),
        vec![
            "-NoLogo".into(),
            "-NoProfile".into(),
            "-ExecutionPolicy".into(),
            "Bypass".into(),
            "-File".into(),
            path.to_string_lossy().into_owned(),
            "-StressLines".into(),
            lines.to_string(),
        ],
        GridSize::new(100, 48, 9, 18),
        None,
        history,
    )
    .expect("worker starts");
    session
}

#[test]
fn configured_scrollback_bounds_retained_history() {
    for history in [0, 4] {
        let session = fixture_with_history(250, history);
        assert_eq!(wait_status(&session), ProcessState::Exited(Some(0)));
        assert!(contains(&session, "fixture-complete"));
        session
            .send(Command::Scroll(1000))
            .expect("scroll after exit");
        assert_eq!(
            session.screen().expect("final snapshot").scroll_offset,
            history
        );
    }
}

#[test]
fn session_start_in_uses_validated_working_directory_and_orders_process_events() {
    let cwd = std::env::current_dir().expect("workspace directory");
    let cwd_text = cwd.to_string_lossy().replace('\'', "''");
    let (session, _) = Session::start_in(
        default_shell().expect("Windows PowerShell path"),
        vec![
            "-NoLogo".into(),
            "-NoProfile".into(),
            "-Command".into(),
            format!(
                "if ((Get-Location).ProviderPath -ne '{cwd_text}') {{ exit 9 }}; [Console]::WriteLine('G1-CWD:PASS'); exit 0"
            ),
        ],
        GridSize::new(100, 32, 9, 18),
        Some(cwd),
    )
    .expect("worker starts");
    let events = session.events();
    let mut observed = Vec::new();
    until(|| {
        while let Ok(event) = events.try_recv() {
            observed.push(event);
        }
        session.state().filter(|state| !state.active()).map(|_| ())
    });
    while let Ok(event) = events.try_recv() {
        observed.push(event);
    }
    assert!(contains(&session, "G1-CWD:PASS"));
    assert_eq!(session.state(), Some(ProcessState::Exited(Some(0))));
    assert!(matches!(
        observed.first(),
        Some(SessionEvent::ProcessChanged(ProcessState::Running(_)))
    ));
    assert!(matches!(
        observed.last(),
        Some(SessionEvent::ProcessChanged(ProcessState::Exited(Some(0))))
    ));
    assert!(session.render_revision() >= 2);
}

#[test]
fn canonical_project_directory_uses_safe_readable_powershell_path() {
    let cwd = std::env::current_dir().expect("workspace directory");
    let canonical = std::fs::canonicalize(cwd).expect("canonical workspace directory");
    let expected = ryftcode_terminal::display_path(&canonical).into_owned();
    let expected = expected.to_string_lossy().replace('\'', "''");
    let (session, _) = Session::start_in(
        default_shell().expect("Windows PowerShell path"),
        vec![
            "-NoLogo".into(),
            "-NoProfile".into(),
            "-Command".into(),
            format!(
                "if ((Get-Location).ProviderPath -ne '{expected}') {{ exit 9 }}; [Console]::WriteLine('READABLE-CWD:PASS'); exit 0"
            ),
        ],
        GridSize::new(100, 32, 9, 18),
        Some(canonical),
    )
    .expect("worker starts");
    assert_eq!(wait_status(&session), ProcessState::Exited(Some(0)));
    assert!(contains(&session, "READABLE-CWD:PASS"));
}

#[test]
fn literal_search_selects_output_without_interpreting_regex_metacharacters() {
    let marker = "G1[search]+literal";
    let (session, _) = Session::start(
        default_shell().expect("Windows PowerShell path"),
        vec![
            "-NoLogo".into(),
            "-NoProfile".into(),
            "-Command".into(),
            format!("[Console]::WriteLine('{marker}'); Start-Sleep -Seconds 2; exit 0"),
        ],
        GridSize::new(100, 32, 9, 18),
    )
    .expect("worker starts");
    until(|| contains(&session, marker).then_some(()));
    let events = session.events();
    session
        .search(marker.into(), SearchDirection::Next)
        .expect("queue bounded search");
    until(|| {
        (session.search_state()
            == Some(SearchState {
                query: marker.into(),
                matched: true,
            }))
        .then_some(())
    });
    assert!(
        session
            .selection()
            .is_some_and(|text| text.contains(marker))
    );
    until(|| {
        while let Ok(event) = events.try_recv() {
            if event
                == SessionEvent::SearchChanged(SearchState {
                    query: marker.into(),
                    matched: true,
                })
            {
                return Some(());
            }
        }
        None
    });
    session
        .search_next(SearchDirection::Previous)
        .expect("queue previous search");
    until(|| {
        session
            .selection()
            .is_some_and(|text| text.contains(marker))
            .then_some(())
    });
    session.stop();
    assert_eq!(wait_status(&session), ProcessState::Stopped);
}

#[test]
fn scrollback_retains_all_stress_lines_after_exit() {
    let session = fixture(6000);
    assert_eq!(wait_status(&session), ProcessState::Exited(Some(0)));
    assert!(contains(&session, "fixture-complete"));
    let mut seen = BTreeSet::new();
    loop {
        let screen = session
            .screen()
            .expect("screen available after process exit");
        for row in rows(&screen) {
            if let Some(id) = row.strip_prefix("stress:").and_then(|row| row.get(..6)) {
                seen.insert(id.parse::<usize>().expect("numeric fixture line"));
            }
        }
        session
            .send(Command::Scroll(40))
            .expect("scroll after exit");
        let end = session.screen().expect("scrollback");
        if end.scroll_offset == screen.scroll_offset {
            break;
        }
    }
    assert_eq!(seen, (1..=6000).collect());
}

#[test]
#[ignore = "starts 20 native shells; run explicitly for the G0 load check"]
fn twenty_sessions_stay_live_and_exit() {
    let start = Instant::now();
    let sessions = (0..20).map(|_| shell()).collect::<Vec<_>>();
    let pids = sessions
        .iter()
        .map(|session| {
            until(|| match session.state()? {
                ProcessState::Running(pid) => Some(pid),
                ProcessState::Failed { stage, error } => panic!("{stage}: {error}"),
                _ => None,
            })
        })
        .collect::<BTreeSet<_>>();
    assert_eq!(pids.len(), 20);
    until(|| {
        sessions
            .iter()
            .all(|session| contains(session, "PS "))
            .then_some(())
    });
    let ready = start.elapsed();
    for (index, session) in sessions.iter().enumerate() {
        send(session, &format!("'R'+'YFT'+{index}\r"));
    }
    until(|| {
        sessions
            .iter()
            .enumerate()
            .all(|(index, session)| contains(session, &format!("RYFT{index}")))
            .then_some(())
    });
    let echoed = start.elapsed();
    for session in &sessions {
        send(session, "exit 0\r");
    }
    for session in &sessions {
        assert_eq!(wait_status(session), ProcessState::Exited(Some(0)));
    }
    eprintln!(
        "20 ConPTY: ready={ready:?}, echoed={echoed:?}, exited={:?}",
        start.elapsed()
    );
}

#[test]
fn invalid_spawn_oversized_input_and_force_kill() {
    let invalid = default_shell()
        .expect("Windows PowerShell path")
        .with_extension("ryftcode-missing");
    let (session, _changes) =
        Session::start(invalid, vec![], GridSize::new(80, 24, 9, 18)).expect("worker starts");
    assert!(matches!(
        wait_status(&session),
        ProcessState::Failed { stage: "spawn", .. }
    ));
    let shell = shell();
    assert_eq!(
        shell.send(Command::Input(vec![0; 32 * 1024])),
        Err(SendError::TooLarge)
    );
    until(|| matches!(shell.state(), Some(ProcessState::Running(_))).then_some(()));
    shell.force_kill();
    assert_eq!(wait_status(&shell), ProcessState::Killed);
}

#[test]
fn ctrl_c_interrupts_the_command_without_stopping_the_shell() {
    if let Some(path) = std::env::var_os("RYFTCODE_INPUT_TRACE") {
        ryftcode_terminal::input_trace::start(std::path::Path::new(&path))
            .expect("open the optional fixture trace");
    }
    let _trace = FlushFixtureTrace;
    let session = shell();
    until(|| contains(&session, "PS ").then_some(()));
    send(
        &session,
        "$global:rcPrompt=0; function global:prompt { $global:rcPrompt++; 'RC-'+'PROMPT-'+$global:rcPrompt+'> ' }\r",
    );
    until(|| contains(&session, "RC-PROMPT-1>").then_some(()));
    send(
        &session,
        "'I'+'NTERRUPTING'; Start-Sleep -Seconds 12; 'U'+'NINTERRUPTED'\r",
    );
    until(|| contains(&session, "INTERRUPTING").then_some(()));
    let sent = Instant::now();
    session.trace_input("fixture-ctrl-c", false, false, 1);
    session.interrupt().expect("queued Ctrl+C");
    let timed_baseline = std::env::var_os("RYFTCODE_TEST_CTRL_C_BASELINE").is_some();
    let mut prompt_seen = false;
    let mut observe_prompt = || {
        if !prompt_seen && contains(&session, "RC-PROMPT-2>") {
            session.trace_input("fixture-first-prompt", false, false, 0);
            prompt_seen = true;
        }
        prompt_seen
    };
    loop {
        let ready = observe_prompt();
        if if timed_baseline {
            sent.elapsed() >= Duration::from_millis(250)
        } else {
            ready
        } {
            break;
        }
        assert!(
            sent.elapsed() < Duration::from_secs(5),
            "PowerShell did not return to the fixture prompt after Ctrl+C"
        );
        thread::sleep(Duration::from_millis(10));
    }
    session.trace_input("fixture-probe", false, false, 0);
    send(&session, "'B'+'ACK'\r");
    let deadline = Instant::now() + Duration::from_secs(5);
    while !contains(&session, "BACK") {
        observe_prompt();
        assert!(
            Instant::now() < deadline,
            "shell did not accept input after Ctrl+C"
        );
        thread::sleep(Duration::from_millis(10));
    }
    observe_prompt();
    session.trace_input("fixture-back", false, false, 0);
    assert!(sent.elapsed() < Duration::from_secs(12));
    assert!(!contains(&session, "UNINTERRUPTED"));
    assert!(matches!(session.state(), Some(ProcessState::Running(_))));
    send(&session, "exit 0\r");
    assert_eq!(wait_status(&session), ProcessState::Exited(Some(0)));
}

struct FlushFixtureTrace;

impl Drop for FlushFixtureTrace {
    fn drop(&mut self) {
        if !ryftcode_terminal::input_trace::flush(Duration::from_secs(1)) {
            eprintln!("fixture trace did not flush");
        }
    }
}

#[test]
fn stop_is_delivered_when_the_input_queue_is_full() {
    let (session, _changes) = Session::start(
        default_shell().expect("Windows PowerShell path"),
        vec![
            "-NoProfile".into(),
            "-Command".into(),
            "Start-Sleep -Seconds 30".into(),
        ],
        GridSize::new(80, 24, 9, 18),
    )
    .expect("worker starts");
    until(|| matches!(session.state(), Some(ProcessState::Running(_))).then_some(()));
    until(
        || match session.send(Command::Input(vec![b'x'; 16 * 1024])) {
            Ok(()) => None,
            Err(SendError::Full) => Some(()),
            Err(error) => panic!("Unexpected PTY input error: {error}"),
        },
    );
    session.stop();
    assert_eq!(wait_status(&session), ProcessState::Stopped);
}

#[test]
#[ignore = "requires RYFTCODE_G0_PWSH to point to an installed PowerShell 7 executable"]
fn installed_pwsh_round_trip() {
    let program = std::env::var_os("RYFTCODE_G0_PWSH").expect("PowerShell 7 executable");
    let (session, _changes) = Session::start(
        PathBuf::from(program),
        vec!["-NoLogo".into(), "-NoProfile".into()],
        GridSize::new(100, 30, 9, 18),
    )
    .expect("worker starts");
    until(|| contains(&session, "PS ").then_some(()));
    send(
        &session,
        "'P'+'WSH:'+$PSVersionTable.PSVersion.ToString()\r",
    );
    until(|| contains(&session, "PWSH:7.").then_some(()));
    send(&session, "exit 0\r");
    assert_eq!(wait_status(&session), ProcessState::Exited(Some(0)));
}

#[test]
#[ignore = "local timing sample; run without a concurrent build or stress check"]
fn powershell_input_to_snapshot_latency() {
    let session = shell();
    until(|| contains(&session, "PS ").then_some(()));
    let mut timings = [Duration::ZERO; 40];
    for (index, sample) in timings.iter_mut().enumerate() {
        let command = format!("'S'+'AMPLE:{index:03}!'\r");
        let marker = format!("SAMPLE:{index:03}!");
        let start = Instant::now();
        send(&session, &command);
        while !contains(&session, &marker) {
            assert!(
                start.elapsed() < Duration::from_secs(5),
                "missing latency marker {index}"
            );
            thread::sleep(Duration::from_millis(1));
        }
        *sample = start.elapsed();
    }
    timings.sort_unstable();
    let milliseconds = |time: Duration| time.as_secs_f64() * 1000.;
    eprintln!(
        "40 PowerShell input-to-snapshot samples: median_ms={:.2} p95_ms={:.2}",
        (milliseconds(timings[19]) + milliseconds(timings[20])) / 2.,
        milliseconds(timings[37]),
    );
    send(&session, "exit 0\r");
    assert_eq!(wait_status(&session), ProcessState::Exited(Some(0)));
}
