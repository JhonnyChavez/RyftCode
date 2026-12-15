use std::{
    path::PathBuf,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{App, Context, Window};
use ryftcode_terminal::{Command, ProcessState, Session};

use super::{Axis, FormAction, Workspace};

fn marker(session: &Session, text: &str) -> bool {
    session.screen().is_some_and(|screen| {
        screen
            .cells
            .iter()
            .map(|cell| cell.text.as_str())
            .collect::<String>()
            .contains(text)
    })
}

async fn wait(timer: &gpui::BackgroundExecutor, mut check: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + Duration::from_secs(8);
    while Instant::now() < deadline {
        if check() {
            return true;
        }
        timer.timer(Duration::from_millis(25)).await;
    }
    false
}

fn width(session: &Session, tag: &str) -> Option<u16> {
    let screen = session.screen()?;
    let text: String = screen.cells.iter().map(|cell| cell.text.as_str()).collect();
    let width = text
        .split_once(tag)?
        .1
        .chars()
        .take_while(|ch| ch.is_ascii_digit())
        .collect::<String>();
    width.parse().ok()
}

fn expect(result: bool, name: &str) -> bool {
    println!("G1_CHECK {} {name}", if result { "PASS" } else { "FAIL" });
    result
}

pub(super) fn observe(window: &mut Window, cx: &mut Context<Workspace>, fixture: PathBuf) {
    let workspace = cx.weak_entity();
    let timer = cx.background_executor().clone();
    window.on_next_frame(|window, _| {
        println!(
            "G1_WINDOW scale={} viewport={:?} client={:?} gpu={:?}",
            window.scale_factor(),
            window.viewport_size(),
            super::native_client_size(window),
            window.gpu_specs()
        );
    });
    window.spawn(cx, async move |cx| {
        let initial = cx.update(|_, cx: &mut App| {
            let view = workspace.upgrade()?;
            let sessions = view.read(cx).sessions.sessions(cx);
            Some((sessions.first()?.clone(), sessions.get(1)?.clone()))
        }).ok().flatten();
        let mut all = Vec::new();
        let mut pass = false;
        if let Some((left, right)) = initial {
            all.extend([left.clone(), right.clone()]);
            pass = 'checks: {
                if !expect(wait(&timer, || marker(&left, "fixture-complete") && marker(&right, "fixture-complete")).await, "two real startup shells") { break 'checks false; }
                let pids = (left.state(), right.state());
                if !expect(matches!(&pids, (Some(ProcessState::Running(a)), Some(ProcessState::Running(b))) if a != b), "distinct live processes") { break 'checks false; }
                let sent = left.send(Command::Input(b"'G1'+'LEFT'; 'G1'+'WIDTHA'+[Console]::WindowWidth\r".to_vec())).is_ok()
                    && right.send(Command::Input(b"'G1'+'RIGHT'\r".to_vec())).is_ok();
                if !expect(sent && wait(&timer, || marker(&left, "G1LEFT") && marker(&right, "G1RIGHT") && width(&left, "G1WIDTHA").is_some()).await
                    && !marker(&left, "G1RIGHT") && !marker(&right, "G1LEFT"), "input/output isolation") { break 'checks false; }
                let first_width = width(&left, "G1WIDTHA").unwrap_or(0);
                let Some((left_id, right_id)) = cx.update(|_, cx| {
                    let view = workspace.upgrade()?;
                    let panes = view.read(cx).layout.active_tab()?.panes();
                    Some((panes.first()?.id, panes.get(1)?.id))
                }).ok().flatten() else { break 'checks false };
                let focus = cx.update(|window, cx| workspace.update(cx, |view, cx| {
                    view.switch(false, false, window, cx);
                    view.layout.active_pane().is_some_and(|pane| pane.id == right_id)
                        && view.layout.active_pane().and_then(|pane| pane.session().and_then(|session| view.sessions.get(session)))
                            .is_some_and(|entity| entity.read(cx).focus.is_focused(window))
                }).unwrap_or(false)).unwrap_or(false);
                if !expect(focus, "pane navigation updates GPUI focus") { break 'checks false; }
                let maximize = cx.update(|window, cx| workspace.update(cx, |view, cx| {
                    view.layout.select_pane(left_id);
                    view.layout.toggle_maximized();
                    view.focus_active(window, cx);
                    cx.notify();
                    view.layout.active_tab().is_some_and(|tab| tab.maximized == Some(left_id))
                }).unwrap_or(false)).unwrap_or(false);
                if !expect(maximize, "maximize active pane") { break 'checks false; }
                timer.timer(Duration::from_millis(350)).await;
                let resize = left.send(Command::Input(b"'G1'+'WIDTHB'+[Console]::WindowWidth\r".to_vec())).is_ok()
                    && wait(&timer, || width(&left, "G1WIDTHB").is_some()).await;
                let second_width = width(&left, "G1WIDTHB").unwrap_or(0);
                println!("G1_GRID columns={first_width}->{second_width}");
                if !expect(resize && second_width > first_width, "resize reached PowerShell") { break 'checks false; }
                let parent = fixture.parent().map(|path| path.to_string_lossy().into_owned()).unwrap_or_default();
                let third = cx.update(|window, cx| workspace.update(cx, |view, cx| {
                    view.layout.toggle_maximized();
                    if view.layout.active_tab().is_none_or(|tab| tab.maximized.is_some()) || !view.layout.move_to_new_tab() { return None; }
                    view.focus_active(window, cx);
                    view.open_form(FormAction::Create(Some(Axis::Down)), window, cx);
                    let form = view.form.as_mut()?;
                    form.fields[0] = "Foundation fixture".into();
                    form.fields[1] = parent;
                    view.submit_form(window, cx);
                    let tab = view.layout.active_tab()?;
                    let active = view.layout.active_pane()?;
                    if tab.panes().len() != 2 || !matches!(tab.root, super::Layout::Split { axis: Axis::Down, .. }) { return None; }
                    { let id = active.session()?; view.sessions.get(id)?.read(cx).session.clone().map(|session| (id, session)) }
                }).ok().flatten()).ok().flatten();
                let Some((third_id, third)) = third else { expect(false, "create vertical split through session form"); break 'checks false };
                all.push(third.clone());
                if !expect(left.state() == pids.0 && right.state() == pids.1, "move, maximize and restore preserve the existing PIDs") { break 'checks false; }
                if !expect(wait(&timer, || marker(&third, "PS") && marker(&third, "fixtures")).await,
                    "form creates vertical split with the selected working directory") { break 'checks false; }
                let detached = cx.update(|window, cx| workspace.update(cx, |view, cx| {
                    view.close_pane(window, cx);
                    view.layout.pane_for(third_id).is_none() && view.sessions.get(third_id).is_some()
                }).unwrap_or(false)).unwrap_or(false);
                if !expect(detached && third.state().is_some_and(|state| state.active()), "close pane keeps live session") { break 'checks false; }
                let reattached = cx.update(|window, cx| workspace.update(cx, |view, cx| {
                    view.select_session(third_id, window, cx);
                    view.layout.active_pane().is_some_and(|pane| pane.session() == Some(third_id))
                        && view.sessions.get(third_id).and_then(|entity| entity.read(cx).session.as_ref()).is_some_and(|session| Rc::ptr_eq(session, &third))
                }).unwrap_or(false)).unwrap_or(false);
                if !expect(reattached, "reopen hidden session without respawn") { break 'checks false; }
                let capture_layout = cx.update(|window, cx| workspace.update(cx, |view, cx| {
                    let Some(third_pane) = view.layout.pane_for(third_id) else { return false };
                    let target_tab = view.layout.tabs().iter().find(|tab| tab.panes().iter().any(|pane| pane.id == left_id)).map(|tab| tab.id);
                    let Some(target_tab) = target_tab else { return false };
                    view.layout.detach(third_pane.id);
                    view.layout.select_tab(target_tab);
                    if view.layout.attach_content(third_pane.content, Some(Axis::Down)).is_none() { return false; }
                    view.open_form(FormAction::Rename(third_id), window, cx);
                    if let Some(form) = &mut view.form { form.fields[0] = "PowerShell · Fixtures".into(); }
                    view.submit_form(window, cx);
                    view.layout.shift_tab(-1);
                    view.sessions.get(third_id).is_some_and(|pane| pane.read(cx).name.as_ref() == "PowerShell · Fixtures")
                }).unwrap_or(false)).unwrap_or(false);
                if !expect(capture_layout, "rename and reorder preserve the session") { break 'checks false; }
                println!("G1_CAPTURE_READY");
                timer.timer(Duration::from_secs(12)).await;
                true
            };
        }
        for session in &all { session.stop(); }
        let closed = wait(&timer, || all.iter().all(|session| session.state().is_some_and(|state| !state.active()))).await;
        println!("G1_DONE pass={} closed={closed}", pass && closed);
        let _ = cx.update(|window, app| {
            window.remove_window();
            app.quit();
        });
    }).detach();
}
