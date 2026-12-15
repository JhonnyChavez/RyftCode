use super::*;
use ryftcode_core::TerminalId;
use ryftcode_storage::{
    ArchivedSessionRecord, ObservedProcessStatus, PersistentId, SessionKind, SessionRecord,
    StorageError,
};

#[derive(Default)]
pub(super) struct Archive {
    pub(super) shown: bool,
    pub(super) busy: bool,
    pub(super) archiving: Option<SessionId>,
    pub(super) records: Vec<ArchivedSessionRecord>,
    pub(super) query: String,
}

impl Workspace {
    pub(super) fn restore_archive_view(
        &mut self,
        id: PersistentId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.persistence.enabled || self.archive.busy || self.closing.get() {
            return;
        }
        let Some(archive) = self
            .archive
            .records
            .iter()
            .find(|record| record.original_session_id == id)
        else {
            return;
        };
        if !self.layout.can_attach(None) {
            self.issue = Some("Close a tab to restore this session view.".into());
            cx.notify();
            return;
        }
        let record = SessionRecord {
            id: PersistentId::new_v4(),
            project_id: self
                .projects
                .records
                .iter()
                .find(|project| archive.project_path.as_ref() == Some(&project.display_path))
                .map(|project| project.id),
            profile_id: None,
            kind: archive.kind,
            provider: archive.provider.clone(),
            title: archive.title.clone(),
            working_directory: archive.working_directory.clone(),
            created_at_unix_seconds: archive.created_at_unix_seconds,
            ended_at_unix_seconds: Some(archive.ended_at_unix_seconds),
            exit_code: archive.exit_code,
            observed_process_status: ObservedProcessStatus::Stopped,
        };
        let appearance = self.terminal_appearance();
        let Some((session, entity)) = self.sessions.restore(
            record.title.clone().into(),
            record.kind == SessionKind::Shell,
            appearance,
            cx,
        ) else {
            self.issue = Some("Close a session to restore this view.".into());
            cx.notify();
            return;
        };
        let Some(pane) = self.layout.attach(session, TerminalId(session.0), None) else {
            self.sessions.remove(session);
            self.issue = Some("Could not restore this session view.".into());
            cx.notify();
            return;
        };
        if let Some(project) = record.project_id {
            self.projects.session_projects.insert(session, project);
        }
        self.persistence.records.insert(session, record);
        self.bind_pane(session, &entity, window, cx);
        self.layout.select_pane(pane.id);
        self.show_home = false;
        self.focus_active(window, cx);
        self.issue = None;
        cx.notify();
    }

    pub(super) fn show_archive(&mut self, cx: &mut Context<Self>) {
        self.archive.shown = true;
        self.projects.show_sidebar = false;
        self.set_sidebar_visible(true);
        self.load_archive(None, cx);
        cx.notify();
    }

    fn load_archive(&mut self, removing: Option<PersistentId>, cx: &mut Context<Self>) {
        if self.archive.busy || self.closing.get() {
            return;
        }
        let Some(storage) = &self.storage else { return };
        let repo = storage.sessions();
        self.archive.busy = true;
        self.issue = None;
        cx.notify();
        cx.spawn(async move |workspace, cx| {
            let result = async {
                if let Some(id) = removing {
                    repo.remove_archive(id).await?;
                }
                repo.archives().await
            }
            .await;
            let _ = workspace.update(cx, |view, cx| {
                view.archive.busy = false;
                match result {
                    Ok(records) => view.archive.records = records,
                    Err(error) => view.issue = Some(format!("Session archive: {error}").into()),
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn confirm_remove_archive(
        &mut self,
        id: PersistentId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let answer = window.prompt(
            PromptLevel::Warning,
            "Delete this archived session?",
            Some("Only the local record will be removed."),
            &["Delete record", "Cancel"],
            cx,
        );
        cx.spawn(async move |workspace, cx| {
            if answer.await == Ok(0) {
                let _ = workspace.update(cx, |view, cx| view.load_archive(Some(id), cx));
            }
        })
        .detach();
    }

    pub(super) fn can_archive(&self, id: SessionId, cx: &gpui::App) -> bool {
        self.persistence.enabled
            && !self.archive.busy
            && !self.projects.busy
            && self.layout.pane_for(id).is_none()
            && self.persistence.records.contains_key(&id)
            && self.sessions.get(id).is_some_and(|pane| {
                if pane.read(cx).recovered {
                    self.persistence
                        .records
                        .get(&id)
                        .is_some_and(|record| record.ended_at_unix_seconds.is_some())
                } else {
                    !SessionManager::status(pane, cx).active()
                }
            })
    }

    pub(super) fn archive_session(&mut self, session: SessionId, cx: &mut Context<Self>) {
        if self.closing.get() || !self.can_archive(session, cx) {
            return;
        }
        let Some(storage) = self.storage.clone() else {
            return;
        };
        let Some(record) = self.persistence.records.get(&session) else {
            return;
        };
        let id = record.id;
        let snapshot = match self.capture_workspace(cx) {
            Ok(Some(snapshot)) => snapshot,
            Ok(None) => return,
            Err(error) => {
                self.issue = Some(format!("Session archive: {error}").into());
                cx.notify();
                return;
            }
        };
        self.archive.busy = true;
        self.archive.archiving = Some(session);
        self.issue = None;
        cx.notify();
        cx.spawn(async move |workspace, cx| {
            let saved = snapshot.commit(&storage).await;
            let mut archived = false;
            let (revision, result) = match saved {
                Ok(revision) => {
                    // If archiving fails, the committed workspace still contains
                    // the detached session, which can be retried or recovered.
                    let archive_revision = revision.checked_add(1);
                    let mut latest_revision = revision;
                    let result = async {
                        let next = archive_revision.ok_or(StorageError::InvalidPersistentState(
                            "layout revision overflow",
                        ))?;
                        storage.sessions().archive(id).await?;
                        archived = true;
                        latest_revision = next;
                        storage.sessions().archives().await
                    }
                    .await;
                    (Some(latest_revision), result)
                }
                Err(error) => (None, Err(error)),
            };
            let _ = workspace.update(cx, |view, cx| {
                view.archive.busy = false;
                view.archive.archiving = None;
                if let Some(revision) = revision {
                    view.persistence.revision = Some(revision);
                }
                if archived {
                    view.sessions.remove(session);
                    view.projects.session_projects.remove(&session);
                    view.persistence.records.remove(&session);
                    view.subscriptions.remove(&session);
                }
                match result {
                    Ok(records) => view.archive.records = records,
                    Err(error) => view.issue = Some(format!("Session archive: {error}").into()),
                }
                cx.notify();
            });
        })
        .detach();
    }
}
