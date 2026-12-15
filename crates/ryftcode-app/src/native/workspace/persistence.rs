use super::*;
use ryftcode_core::TerminalId;
use ryftcode_storage::{
    LayoutNode, LayoutRevision, LayoutSnapshot, LayoutTab, ObservedProcessStatus as Observed,
    PersistentId, SessionKind, SessionRecord, SplitAxis, StorageError, WorkspaceRecord,
    WorkspaceSnapshot,
};

// Stable key for the MVP's single local workspace.
pub(super) const LOCAL_WORKSPACE: PersistentId =
    PersistentId::from_u128(0xd852afea_53db_4470_8cdb_00dda8843425);

#[derive(Default)]
pub(super) struct Persistence {
    pub(super) enabled: bool,
    pub(super) revision: Option<LayoutRevision>,
    pub(super) records: BTreeMap<SessionId, SessionRecord>,
}

pub(super) struct Save {
    workspace: WorkspaceRecord,
    records: Vec<SessionRecord>,
    layout: LayoutSnapshot,
    revision: Option<LayoutRevision>,
}

impl Save {
    pub(super) async fn commit(
        self,
        storage: &StorageRepository,
    ) -> Result<LayoutRevision, StorageError> {
        storage
            .workspaces()
            .save(self.workspace, self.records, self.layout, self.revision)
            .await
    }
}

pub(super) fn utc_seconds() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .and_then(|duration| i64::try_from(duration.as_secs()).ok())
        .unwrap_or_default()
}

pub(super) fn record_for_launch(launch: &Launch) -> Option<SessionRecord> {
    Some(SessionRecord {
        id: PersistentId::new_v4(),
        project_id: None,
        profile_id: None,
        kind: if launch.program.is_none() {
            SessionKind::Shell
        } else {
            SessionKind::Custom
        },
        provider: None,
        title: launch.name.clone(),
        working_directory: launch
            .cwd
            .clone()
            .or_else(|| std::env::current_dir().ok())?,
        created_at_unix_seconds: utc_seconds(),
        ended_at_unix_seconds: None,
        exit_code: None,
        observed_process_status: Observed::Starting,
    })
}

fn ui_id(id: u64) -> PersistentId {
    PersistentId::from_u128(u128::from(id))
}

fn capture_tree(
    tree: &Layout,
    records: &BTreeMap<SessionId, SessionRecord>,
    conversations: &BTreeMap<
        ryftcode_core::agent::ConversationId,
        super::conversation::Conversation,
    >,
    review: &BTreeMap<ryftcode_core::DocumentId, super::review::ReviewPane>,
) -> Result<LayoutNode, StorageError> {
    Ok(match tree {
        Layout::Leaf(pane) => match pane.content {
            ryftcode_core::PaneContent::Terminal { session, .. } => LayoutNode::Leaf {
                id: ui_id(pane.id.0),
                session: records
                    .get(&session)
                    .ok_or(StorageError::InvalidPersistentState(
                        "session directory is unavailable",
                    ))?
                    .id,
            },
            ryftcode_core::PaneContent::Conversation(conversation) => LayoutNode::Conversation {
                id: ui_id(pane.id.0),
                conversation: conversation.0,
                metadata: conversations
                    .get(&conversation)
                    .and_then(|entry| entry.metadata.clone()),
            },
            ryftcode_core::PaneContent::Document(document) => LayoutNode::Review {
                id: ui_id(pane.id.0),
                document: document.0,
                metadata: review
                    .get(&document)
                    .ok_or(StorageError::InvalidPersistentState(
                        "missing review view reference",
                    ))?
                    .metadata
                    .clone(),
            },
        },
        Layout::Split {
            axis,
            ratio,
            first,
            second,
            ..
        } => LayoutNode::Split {
            axis: match axis {
                Axis::Right => SplitAxis::Right,
                Axis::Down => SplitAxis::Down,
            },
            ratio: *ratio,
            first: Box::new(capture_tree(first, records, conversations, review)?),
            second: Box::new(capture_tree(second, records, conversations, review)?),
        },
    })
}

fn attach_seed(
    tree: &LayoutNode,
    axis: Option<Axis>,
    manager: &mut WorkspaceManager,
    sessions: &BTreeMap<PersistentId, SessionId>,
    panes: &mut BTreeMap<PersistentId, PaneId>,
) -> Option<PaneId> {
    match tree {
        LayoutNode::Leaf { id, session } => {
            let session = *sessions.get(session)?;
            let pane = manager.attach(session, TerminalId(session.0), axis)?.id;
            panes.insert(*id, pane);
            Some(pane)
        }
        LayoutNode::Conversation {
            id, conversation, ..
        } => {
            let content = ryftcode_core::PaneContent::Conversation(
                ryftcode_core::agent::ConversationId(*conversation),
            );
            let pane = manager.attach_content(content, axis)?.id;
            panes.insert(*id, pane);
            Some(pane)
        }
        LayoutNode::Review { id, document, .. } => {
            let pane = manager
                .attach_content(
                    ryftcode_core::PaneContent::Document(ryftcode_core::DocumentId(*document)),
                    axis,
                )?
                .id;
            panes.insert(*id, pane);
            Some(pane)
        }
        LayoutNode::Split { first, .. } => attach_seed(first, axis, manager, sessions, panes),
    }
}

// Attach both branches before growing their children to preserve tree nesting.
fn restore_tree(
    tree: &LayoutNode,
    first_pane: PaneId,
    manager: &mut WorkspaceManager,
    sessions: &BTreeMap<PersistentId, SessionId>,
    panes: &mut BTreeMap<PersistentId, PaneId>,
) -> Option<()> {
    if let LayoutNode::Split {
        axis,
        ratio,
        first,
        second,
    } = tree
    {
        manager.select_pane(first_pane);
        let axis = match axis {
            SplitAxis::Right => Axis::Right,
            SplitAxis::Down => Axis::Down,
        };
        let second_pane = attach_seed(second, Some(axis), manager, sessions, panes)?;
        manager.resize(second_pane, *ratio).then_some(())?;
        restore_tree(first, first_pane, manager, sessions, panes)?;
        restore_tree(second, second_pane, manager, sessions, panes)?;
    }
    Some(())
}

fn rebuild(
    snapshot: &LayoutSnapshot,
    sessions: &BTreeMap<PersistentId, SessionId>,
) -> Result<WorkspaceManager, StorageError> {
    snapshot.validate()?;
    let mut manager = WorkspaceManager::new(WorkspaceId(1));
    let mut selected = None;
    let result = (|| {
        for tab in &snapshot.tabs {
            let mut panes = BTreeMap::new();
            let seed = attach_seed(&tab.root, None, &mut manager, sessions, &mut panes)?;
            restore_tree(&tab.root, seed, &mut manager, sessions, &mut panes)?;
            let current = manager.active_tab()?.id;
            if Some(tab.id) == snapshot.active_tab {
                selected = Some(current);
            }
            manager.select_pane(*panes.get(&tab.maximized_pane.unwrap_or(tab.active_pane))?);
            if tab.maximized_pane.is_some() {
                manager.toggle_maximized();
            }
        }
        if let Some(selected) = selected {
            manager.select_tab(selected);
        }
        Some(manager)
    })();
    result.ok_or(StorageError::InvalidLayout(
        "could not restore the panel tree",
    ))
}

impl Workspace {
    pub(super) fn restore_workspace(
        &mut self,
        snapshot: WorkspaceSnapshot,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), StorageError> {
        let ids: BTreeMap<_, _> = snapshot
            .sessions
            .iter()
            .zip(1..)
            .map(|(record, id)| (record.id, SessionId(id)))
            .collect();
        let layout = rebuild(&snapshot.layout, &ids)?;
        let appearance = self.terminal_appearance();
        for record in snapshot.sessions {
            let (id, pane) = self
                .sessions
                .restore(
                    record.title.clone().into(),
                    record.kind == SessionKind::Shell,
                    appearance,
                    cx,
                )
                .ok_or(StorageError::InvalidLayout(
                    "restored session limit exceeded",
                ))?;
            self.bind_pane(id, &pane, window, cx);
            if let Some(project) = record.project_id {
                self.projects.session_projects.insert(id, project);
            }
            self.persistence.records.insert(id, record);
        }
        self.layout = layout;
        let mut nodes: Vec<_> = snapshot.layout.tabs.iter().map(|tab| &tab.root).collect();
        while let Some(node) = nodes.pop() {
            match node {
                LayoutNode::Conversation {
                    conversation,
                    metadata,
                    ..
                } => {
                    self.conversations.insert(
                        ryftcode_core::agent::ConversationId(*conversation),
                        super::conversation::Conversation::restored(metadata.clone()),
                    );
                }
                LayoutNode::Review {
                    document, metadata, ..
                } => {
                    self.review_panes.insert(
                        ryftcode_core::DocumentId(*document),
                        super::review::ReviewPane::new(metadata.clone(), cx.focus_handle()),
                    );
                }
                LayoutNode::Split { first, second, .. } => {
                    nodes.extend([first.as_ref(), second.as_ref()])
                }
                LayoutNode::Leaf { .. } => {}
            }
        }
        self.projects.selected = snapshot.layout.selected_project;
        if self.projects.selected().is_none() {
            self.projects.selected = None;
        }
        self.persistence.revision = Some(snapshot.revision);
        // The user can review the recovered views by selecting their tab.
        // Keep focus on Home until that explicit action.
        Ok(())
    }

    pub(super) fn capture_workspace(&self, cx: &gpui::App) -> Result<Option<Save>, StorageError> {
        if !self.persistence.enabled {
            return Ok(None);
        }
        let selected = self.projects.selected().map(|project| project.id);
        let now = utc_seconds();
        let mut records = self.persistence.records.clone();
        for (id, pane) in self.sessions.entries() {
            let Some(record) = records.get_mut(&id) else {
                return Err(StorageError::InvalidPersistentState(
                    "session directory is unavailable",
                ));
            };
            record.title = pane.read(cx).name.to_string();
            record.project_id = self
                .projects
                .session_projects
                .get(&id)
                .copied()
                .filter(|id| {
                    self.projects
                        .records
                        .iter()
                        .any(|project| project.id == *id)
                });
            if !pane.read(cx).recovered {
                record.exit_code = None;
                record.observed_process_status = match SessionManager::status(pane, cx) {
                    ProcessStatus::Starting | ProcessStatus::Running(_) => Observed::Interrupted,
                    ProcessStatus::Exited(code) => {
                        record.exit_code = code.map(i64::from);
                        Observed::Exited
                    }
                    ProcessStatus::Failed { .. } => Observed::Failed,
                    ProcessStatus::Stopped | ProcessStatus::Killed => Observed::Stopped,
                };
                record.ended_at_unix_seconds = (record.observed_process_status
                    != Observed::Interrupted)
                    .then(|| record.ended_at_unix_seconds.unwrap_or(now));
            }
        }
        let tabs = self
            .layout
            .tabs()
            .iter()
            .map(|tab| {
                Ok(LayoutTab {
                    id: ui_id(tab.id.0),
                    root: capture_tree(
                        &tab.root,
                        &records,
                        &self.conversations,
                        &self.review_panes,
                    )?,
                    active_pane: ui_id(tab.active.0),
                    maximized_pane: tab.maximized.map(|id| ui_id(id.0)),
                })
            })
            .collect::<Result<_, StorageError>>()?;
        Ok(Some(Save {
            workspace: WorkspaceRecord {
                id: LOCAL_WORKSPACE,
                selected_project_id: selected,
                name: "Local workspace".into(),
                updated_at_unix_seconds: now,
            },
            records: records.into_values().collect(),
            layout: LayoutSnapshot {
                open_projects: selected.into_iter().collect(),
                selected_project: selected,
                tabs,
                active_tab: self.layout.active_tab().map(|tab| ui_id(tab.id.0)),
                sidebar_width: f32::from(self.sidebar_width).round() as u16,
                sidebar_visible: self.sidebar_visible,
                ..LayoutSnapshot::default()
            },
            revision: self.persistence.revision,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restoring_nested_splits_preserves_axis_ratio_and_selection() {
        let leaf = |id| LayoutNode::Leaf {
            id: ui_id(id),
            session: ui_id(id + 10),
        };
        let snapshot = LayoutSnapshot {
            tabs: vec![LayoutTab {
                id: ui_id(1),
                root: LayoutNode::Split {
                    axis: SplitAxis::Right,
                    ratio: 0.6,
                    first: Box::new(LayoutNode::Split {
                        axis: SplitAxis::Down,
                        ratio: 0.4,
                        first: Box::new(leaf(1)),
                        second: Box::new(leaf(2)),
                    }),
                    second: Box::new(leaf(3)),
                },
                active_pane: ui_id(2),
                maximized_pane: None,
            }],
            active_tab: Some(ui_id(1)),
            ..LayoutSnapshot::default()
        };
        let sessions = (1..=3).map(|id| (ui_id(id + 10), SessionId(id))).collect();
        let manager = rebuild(&snapshot, &sessions).expect("valid saved workspace");
        let tab = manager.active_tab().expect("restored tab");
        let Layout::Split {
            axis: Axis::Right,
            ratio,
            first,
            second,
            ..
        } = &tab.root
        else {
            panic!("outer split was not preserved");
        };
        assert!((ratio - 0.6).abs() < f32::EPSILON);
        assert!(
            matches!(first.as_ref(), Layout::Split { axis: Axis::Down, ratio, .. }
            if (*ratio - 0.4).abs() < f32::EPSILON)
        );
        assert!(
            matches!(second.as_ref(), Layout::Leaf(pane) if pane.session() == Some(SessionId(3)))
        );
        assert_eq!(
            manager.active_pane().and_then(|pane| pane.session()),
            Some(SessionId(2))
        );
    }
}
