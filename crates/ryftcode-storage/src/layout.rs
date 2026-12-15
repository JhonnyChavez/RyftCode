use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::StorageError;
use crate::settings::{MAX_SIDEBAR_WIDTH, MIN_SIDEBAR_WIDTH};

pub const LAYOUT_VERSION: u32 = 3;
pub const MAX_LAYOUT_BYTES: usize = 128 * 1024;
const MAX_DEPTH: usize = 5;
const MAX_TABS: usize = 12;
const MAX_PANES: usize = 32;
const MAX_PROJECTS: usize = 128;

pub type LayoutRevision = i64;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LayoutSnapshot {
    pub version: u32,
    pub open_projects: Vec<Uuid>,
    pub selected_project: Option<Uuid>,
    pub tabs: Vec<LayoutTab>,
    pub active_tab: Option<Uuid>,
    pub sidebar_width: u16,
    pub sidebar_visible: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LayoutTab {
    pub id: Uuid,
    pub root: LayoutNode,
    pub active_pane: Uuid,
    pub maximized_pane: Option<Uuid>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum LayoutNode {
    Leaf {
        id: Uuid,
        session: Uuid,
    },
    Conversation {
        id: Uuid,
        conversation: u64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        metadata: Option<ConversationMetadata>,
    },
    Review {
        id: Uuid,
        document: u64,
        metadata: ReviewMetadata,
    },
    Split {
        axis: SplitAxis,
        ratio: f32,
        first: Box<Self>,
        second: Box<Self>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewMetadata {
    pub project: Uuid,
    pub view: ReviewView,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ReviewView {
    Explorer,
    Changes,
    Code { path: String },
    Diff { path: String, group: ReviewGroup },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewGroup {
    Staged,
    Unstaged,
    Untracked,
}

impl ReviewView {
    pub fn valid_reference(&self) -> bool {
        match self {
            Self::Explorer | Self::Changes => true,
            Self::Code { path } | Self::Diff { path, .. } => {
                !path.is_empty()
                    && path.len() <= 4096
                    && !path.contains(':')
                    && !path.chars().any(char::is_control)
                    && path
                        .split(['/', '\\'])
                        .all(|part| !matches!(part, "" | "." | ".."))
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConversationMetadata {
    pub project: Option<Uuid>,
    pub provider: ConversationProvider,
    pub title: String,
    pub created_at: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConversationProvider {
    OpenCode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SplitAxis {
    Right,
    Down,
}

impl Default for LayoutSnapshot {
    fn default() -> Self {
        Self {
            version: LAYOUT_VERSION,
            open_projects: Vec::new(),
            selected_project: None,
            tabs: Vec::new(),
            active_tab: None,
            sidebar_width: 248,
            sidebar_visible: false,
        }
    }
}

impl LayoutSnapshot {
    pub fn validate(&self) -> Result<(), StorageError> {
        if !matches!(self.version, 1 | 2 | LAYOUT_VERSION) {
            return Err(StorageError::InvalidLayout("unsupported layout version"));
        }
        if self.tabs.len() > MAX_TABS
            || self.open_projects.len() > MAX_PROJECTS
            || !(MIN_SIDEBAR_WIDTH..=MAX_SIDEBAR_WIDTH).contains(&self.sidebar_width)
        {
            return Err(StorageError::InvalidLayout("layout limits exceeded"));
        }
        let projects: HashSet<_> = self.open_projects.iter().copied().collect();
        if projects.len() != self.open_projects.len()
            || projects.contains(&Uuid::nil())
            || self
                .selected_project
                .is_some_and(|id| !projects.contains(&id))
        {
            return Err(StorageError::InvalidLayout("invalid project selection"));
        }

        let mut tabs = HashSet::new();
        let mut panes = HashSet::new();
        let mut sessions = HashSet::new();
        let mut conversations = HashSet::new();
        let mut documents = HashSet::new();
        for tab in &self.tabs {
            if tab.id.is_nil() || !tabs.insert(tab.id) {
                return Err(StorageError::InvalidLayout("invalid or duplicate tab ID"));
            }
            let mut tab_panes = HashSet::new();
            let mut nodes = vec![(&tab.root, 0)];
            while let Some((node, depth)) = nodes.pop() {
                if depth > MAX_DEPTH {
                    return Err(StorageError::InvalidLayout("panel tree is too deep"));
                }
                match node {
                    LayoutNode::Leaf { id, session } => {
                        if id.is_nil()
                            || session.is_nil()
                            || !panes.insert(*id)
                            || !sessions.insert(*session)
                            || panes.len() > MAX_PANES
                        {
                            return Err(StorageError::InvalidLayout(
                                "invalid or duplicate pane/session",
                            ));
                        }
                        tab_panes.insert(*id);
                    }
                    LayoutNode::Conversation {
                        id,
                        conversation,
                        metadata,
                    } => {
                        if self.version == 1
                            || id.is_nil()
                            || *conversation == 0
                            || metadata.as_ref().is_some_and(|metadata| {
                                metadata.title.len() > 240
                                    || metadata.title.trim().is_empty()
                                    || metadata.title.chars().any(char::is_control)
                                    || metadata.project.is_some_and(|id| id.is_nil())
                            })
                            || !panes.insert(*id)
                            || !conversations.insert(*conversation)
                            || panes.len() > MAX_PANES
                        {
                            return Err(StorageError::InvalidLayout("invalid conversation pane"));
                        }
                        tab_panes.insert(*id);
                    }
                    LayoutNode::Review {
                        id,
                        document,
                        metadata,
                    } => {
                        if self.version < 3
                            || id.is_nil()
                            || *document == 0
                            || metadata.project.is_nil()
                            || !metadata.view.valid_reference()
                            || !panes.insert(*id)
                            || !documents.insert(*document)
                            || panes.len() > MAX_PANES
                        {
                            return Err(StorageError::InvalidLayout("invalid review pane"));
                        }
                        tab_panes.insert(*id);
                    }
                    LayoutNode::Split {
                        ratio,
                        first,
                        second,
                        ..
                    } => {
                        if !(0.15..=0.85).contains(ratio) {
                            return Err(StorageError::InvalidLayout("invalid split ratio"));
                        }
                        nodes.push((first.as_ref(), depth + 1));
                        nodes.push((second.as_ref(), depth + 1));
                    }
                }
            }
            if !tab_panes.contains(&tab.active_pane)
                || tab
                    .maximized_pane
                    .is_some_and(|id| !tab_panes.contains(&id))
            {
                return Err(StorageError::InvalidLayout("invalid pane selection"));
            }
        }
        match self.active_tab {
            Some(id) if tabs.contains(&id) => Ok(()),
            None if tabs.is_empty() => Ok(()),
            _ => Err(StorageError::InvalidLayout("invalid tab selection")),
        }
    }

    /// References in tab and panel order. Stored layouts are validated before use.
    pub fn session_ids(&self) -> Vec<Uuid> {
        let mut sessions = Vec::new();
        let mut nodes: Vec<_> = self.tabs.iter().rev().map(|tab| &tab.root).collect();
        while let Some(node) = nodes.pop() {
            match node {
                LayoutNode::Leaf { session, .. } => sessions.push(*session),
                LayoutNode::Conversation { .. } | LayoutNode::Review { .. } => {}
                LayoutNode::Split { first, second, .. } => {
                    nodes.push(second.as_ref());
                    nodes.push(first.as_ref());
                }
            }
        }
        sessions
    }

    pub fn encode(&self) -> Result<Vec<u8>, StorageError> {
        self.validate()?;
        let data = serde_json::to_vec(self)?;
        if data.len() > MAX_LAYOUT_BYTES {
            return Err(StorageError::InvalidLayout("layout size limit exceeded"));
        }
        Ok(data)
    }

    pub fn decode(data: &[u8]) -> Result<Self, StorageError> {
        if data.len() > MAX_LAYOUT_BYTES {
            return Err(StorageError::InvalidLayout("layout size limit exceeded"));
        }
        let snapshot: Self = serde_json::from_slice(data)
            .map_err(|_| StorageError::InvalidLayout("malformed layout JSON"))?;
        snapshot.validate()?;
        Ok(snapshot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_one_terminals_reopen_and_version_two_conversations_round_trip() {
        let tab_id = Uuid::new_v4();
        let pane_id = Uuid::new_v4();
        let session = Uuid::new_v4();
        let mut snapshot = LayoutSnapshot {
            version: 1,
            active_tab: Some(tab_id),
            tabs: vec![LayoutTab {
                id: tab_id,
                root: LayoutNode::Leaf {
                    id: pane_id,
                    session,
                },
                active_pane: pane_id,
                maximized_pane: None,
            }],
            ..LayoutSnapshot::default()
        };
        assert_eq!(
            LayoutSnapshot::decode(&snapshot.encode().unwrap())
                .unwrap()
                .session_ids(),
            vec![session]
        );
        snapshot.tabs[0].root = LayoutNode::Conversation {
            id: pane_id,
            conversation: 7,
            metadata: Some(ConversationMetadata {
                project: Some(Uuid::new_v4()),
                provider: ConversationProvider::OpenCode,
                title: "OpenCode".into(),
                created_at: 1,
            }),
        };
        assert!(snapshot.encode().is_err());
        snapshot.version = LAYOUT_VERSION;
        let restored = LayoutSnapshot::decode(&snapshot.encode().unwrap()).unwrap();
        assert_eq!(restored, snapshot);
        assert!(restored.session_ids().is_empty());
    }

    #[test]
    fn sidebar_defaults_collapsed_and_explicit_layout_values_round_trip() {
        assert!(!LayoutSnapshot::default().sidebar_visible);
        for visible in [false, true] {
            let snapshot = LayoutSnapshot {
                sidebar_visible: visible,
                ..Default::default()
            };
            let encoded = snapshot.encode().unwrap();
            assert_eq!(LayoutSnapshot::decode(&encoded).unwrap(), snapshot);
        }
    }

    #[test]
    fn review_layout_round_trips_references_and_keeps_old_versions_readable() {
        let tab = Uuid::new_v4();
        let pane = Uuid::new_v4();
        let other = Uuid::new_v4();
        let session = Uuid::new_v4();
        let mut snapshot = LayoutSnapshot {
            active_tab: Some(tab),
            tabs: vec![LayoutTab {
                id: tab,
                active_pane: pane,
                maximized_pane: Some(pane),
                root: LayoutNode::Split {
                    axis: SplitAxis::Right,
                    ratio: 0.38,
                    first: Box::new(LayoutNode::Leaf { id: other, session }),
                    second: Box::new(LayoutNode::Review {
                        id: pane,
                        document: 7,
                        metadata: ReviewMetadata {
                            project: Uuid::new_v4(),
                            view: ReviewView::Diff {
                                path: "src/archivo ñ.rs".into(),
                                group: ReviewGroup::Staged,
                            },
                        },
                    }),
                },
            }],
            ..Default::default()
        };
        let restored = LayoutSnapshot::decode(&snapshot.encode().unwrap()).unwrap();
        assert_eq!(restored, snapshot);
        assert_eq!(restored.session_ids(), vec![session]);
        snapshot.version = 2;
        assert!(snapshot.encode().is_err());
        let LayoutNode::Split { second, .. } = &mut snapshot.tabs[0].root else {
            unreachable!()
        };
        **second = LayoutNode::Conversation {
            id: pane,
            conversation: 3,
            metadata: None,
        };
        assert_eq!(
            LayoutSnapshot::decode(&snapshot.encode().unwrap()).unwrap(),
            snapshot
        );
        assert!(
            !ReviewView::Code {
                path: "src/../outside.txt".into()
            }
            .valid_reference()
        );
        assert!(
            !ReviewView::Code {
                path: "\\absolute.txt".into()
            }
            .valid_reference()
        );
    }

    #[test]
    fn encodes_a_core_tree_with_32_sessions_and_five_levels() {
        use ryftcode_core::{Axis, Layout, SessionId, TerminalId, WorkspaceId, WorkspaceManager};

        fn persisted_tree(tree: &Layout) -> LayoutNode {
            match tree {
                Layout::Leaf(pane) => LayoutNode::Leaf {
                    id: Uuid::from_u128(u128::from(pane.id.0)),
                    session: Uuid::from_u128(u128::from(pane.session().unwrap().0)),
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
                    first: Box::new(persisted_tree(first)),
                    second: Box::new(persisted_tree(second)),
                },
            }
        }

        let mut core = WorkspaceManager::new(WorkspaceId(1));
        let first = core.attach(SessionId(1), TerminalId(1), None).unwrap();
        let mut leaves = vec![first.id];
        let mut next = 2;
        for level in 0..5 {
            let axis = if level % 2 == 0 {
                Axis::Right
            } else {
                Axis::Down
            };
            let mut expanded = Vec::with_capacity(leaves.len() * 2);
            for leaf in leaves {
                assert!(core.select_pane(leaf));
                let sibling = core
                    .attach(SessionId(next), TerminalId(next), Some(axis))
                    .unwrap();
                next += 1;
                expanded.extend([leaf, sibling.id]);
            }
            leaves = expanded;
        }
        assert_eq!(leaves.len(), 32);
        assert!(!core.can_attach(Some(Axis::Right)));

        let tab = core.active_tab().unwrap();
        let id = Uuid::from_u128(u128::from(tab.id.0));
        let snapshot = LayoutSnapshot {
            tabs: vec![LayoutTab {
                id,
                root: persisted_tree(&tab.root),
                active_pane: Uuid::from_u128(u128::from(tab.active.0)),
                maximized_pane: None,
            }],
            active_tab: Some(id),
            ..Default::default()
        };
        let encoded = snapshot.encode().unwrap();
        assert!(encoded.len() <= MAX_LAYOUT_BYTES);
        let decoded = LayoutSnapshot::decode(&encoded).unwrap();
        assert_eq!(decoded.session_ids().len(), 32);
        assert_eq!(decoded, snapshot);
    }

    fn leaf() -> LayoutNode {
        LayoutNode::Leaf {
            id: Uuid::new_v4(),
            session: Uuid::new_v4(),
        }
    }

    #[test]
    fn corrupt_and_oversized_json_is_rejected() {
        assert!(LayoutSnapshot::decode(b"{]").is_err());
        assert!(LayoutSnapshot::decode(&vec![b' '; MAX_LAYOUT_BYTES + 1]).is_err());
        let snapshot = LayoutSnapshot::default();
        assert_eq!(
            LayoutSnapshot::decode(&snapshot.encode().unwrap()).unwrap(),
            snapshot
        );
    }

    #[test]
    fn excessive_depth_and_invalid_selection_are_rejected() {
        let tab = Uuid::new_v4();
        let pane = Uuid::new_v4();
        let mut snapshot = LayoutSnapshot {
            active_tab: Some(tab),
            tabs: vec![LayoutTab {
                id: tab,
                root: LayoutNode::Leaf {
                    id: pane,
                    session: Uuid::new_v4(),
                },
                active_pane: pane,
                maximized_pane: None,
            }],
            ..Default::default()
        };
        assert!(snapshot.validate().is_ok());
        snapshot.tabs[0].maximized_pane = Some(Uuid::nil());
        assert!(snapshot.validate().is_err());
        snapshot.tabs[0].maximized_pane = None;
        for _ in 0..=MAX_DEPTH {
            snapshot.tabs[0].root = LayoutNode::Split {
                axis: SplitAxis::Right,
                ratio: 0.5,
                first: Box::new(snapshot.tabs[0].root.clone()),
                second: Box::new(leaf()),
            };
        }
        assert!(matches!(
            snapshot.validate(),
            Err(StorageError::InvalidLayout("panel tree is too deep"))
        ));
    }
}
