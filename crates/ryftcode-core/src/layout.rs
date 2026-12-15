use crate::{PaneId, SessionId, TabId, TerminalId, WorkspaceId, agent::ConversationId};

const MAX_DEPTH: usize = 5;
const MAX_TABS: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    Right,
    Down,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct DocumentId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaneContent {
    Terminal {
        session: SessionId,
        terminal: TerminalId,
    },
    Conversation(ConversationId),
    Document(DocumentId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pane {
    pub id: PaneId,
    pub content: PaneContent,
}

impl Pane {
    pub fn session(self) -> Option<SessionId> {
        match self.content {
            PaneContent::Terminal { session, .. } => Some(session),
            _ => None,
        }
    }

    pub fn terminal(self) -> Option<TerminalId> {
        match self.content {
            PaneContent::Terminal { terminal, .. } => Some(terminal),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub enum Layout {
    Leaf(Pane),
    Split {
        pivot: PaneId,
        axis: Axis,
        ratio: f32,
        first: Box<Self>,
        second: Box<Self>,
    },
}

impl Layout {
    fn find(&self, matches: &impl Fn(Pane) -> bool) -> Option<Pane> {
        match self {
            Self::Leaf(pane) => matches(*pane).then_some(*pane),
            Self::Split { first, second, .. } => {
                first.find(matches).or_else(|| second.find(matches))
            }
        }
    }

    pub fn panes(&self, out: &mut Vec<Pane>) {
        match self {
            Self::Leaf(pane) => out.push(*pane),
            Self::Split { first, second, .. } => {
                first.panes(out);
                second.panes(out);
            }
        }
    }

    fn depth_of(&self, id: PaneId) -> Option<usize> {
        match self {
            Self::Leaf(pane) => (pane.id == id).then_some(0),
            Self::Split { first, second, .. } => first
                .depth_of(id)
                .or_else(|| second.depth_of(id))
                .map(|depth| depth + 1),
        }
    }

    fn split(&mut self, target: PaneId, pane: Pane, axis: Axis) -> bool {
        match self {
            Self::Leaf(previous) if previous.id == target => {
                *self = Self::Split {
                    pivot: pane.id,
                    axis,
                    ratio: 0.5,
                    first: Box::new(Self::Leaf(*previous)),
                    second: Box::new(Self::Leaf(pane)),
                };
                true
            }
            Self::Leaf(_) => false,
            Self::Split { first, second, .. } => {
                first.split(target, pane, axis) || second.split(target, pane, axis)
            }
        }
    }

    fn without(self, target: PaneId) -> Option<Self> {
        match self {
            Self::Leaf(pane) => (pane.id != target).then_some(Self::Leaf(pane)),
            Self::Split {
                pivot,
                axis,
                ratio,
                first,
                second,
            } => match (first.without(target), second.without(target)) {
                (Some(first), Some(second)) => Some(Self::Split {
                    pivot,
                    axis,
                    ratio,
                    first: Box::new(first),
                    second: Box::new(second),
                }),
                (first, second) => first.or(second),
            },
        }
    }

    fn set_ratio(&mut self, target: PaneId, value: f32) -> bool {
        match self {
            Self::Split { pivot, ratio, .. } if *pivot == target => {
                *ratio = value.clamp(0.15, 0.85);
                true
            }
            Self::Split { first, second, .. } => {
                first.set_ratio(target, value) || second.set_ratio(target, value)
            }
            Self::Leaf(_) => false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Tab {
    pub id: TabId,
    pub root: Layout,
    pub active: PaneId,
    pub maximized: Option<PaneId>,
}

impl Tab {
    pub fn panes(&self) -> Vec<Pane> {
        let mut panes = Vec::new();
        self.root.panes(&mut panes);
        panes
    }
}

pub struct WorkspaceManager {
    pub id: WorkspaceId,
    tabs: Vec<Tab>,
    selected: Option<TabId>,
    next: u64,
}

impl WorkspaceManager {
    pub fn new(id: WorkspaceId) -> Self {
        Self {
            id,
            tabs: Vec::new(),
            selected: None,
            next: 1,
        }
    }

    pub fn tabs(&self) -> &[Tab] {
        &self.tabs
    }

    pub fn active_tab(&self) -> Option<&Tab> {
        self.tabs.iter().find(|tab| Some(tab.id) == self.selected)
    }

    fn active_mut(&mut self) -> Option<&mut Tab> {
        self.tabs
            .iter_mut()
            .find(|tab| Some(tab.id) == self.selected)
    }

    pub fn active_pane(&self) -> Option<Pane> {
        let tab = self.active_tab()?;
        tab.root.find(&|pane| pane.id == tab.active)
    }

    pub fn pane_for(&self, session: SessionId) -> Option<Pane> {
        self.tabs
            .iter()
            .find_map(|tab| tab.root.find(&|pane| pane.session() == Some(session)))
    }

    pub fn select_tab(&mut self, id: TabId) -> bool {
        if self.tabs.iter().any(|tab| tab.id == id) {
            self.selected = Some(id);
            return true;
        }
        false
    }

    pub fn select_pane(&mut self, id: PaneId) -> bool {
        if let Some(tab) = self
            .tabs
            .iter_mut()
            .find(|tab| tab.root.depth_of(id).is_some())
        {
            tab.active = id;
            if tab.maximized.is_some() {
                tab.maximized = Some(id);
            }
            self.selected = Some(tab.id);
            return true;
        }
        false
    }

    pub fn can_attach(&self, axis: Option<Axis>) -> bool {
        if axis.is_some()
            && let Some(tab) = self.active_tab()
        {
            return tab
                .root
                .depth_of(tab.active)
                .is_some_and(|depth| depth < MAX_DEPTH);
        }
        self.tabs.len() < MAX_TABS
    }

    pub fn attach(
        &mut self,
        session: SessionId,
        terminal: TerminalId,
        axis: Option<Axis>,
    ) -> Option<Pane> {
        self.attach_content(PaneContent::Terminal { session, terminal }, axis)
    }

    pub fn attach_content(&mut self, content: PaneContent, axis: Option<Axis>) -> Option<Pane> {
        if let Some(pane) = self.tabs.iter().find_map(|tab| {
            tab.root.find(&|pane| match (pane.content, content) {
                (
                    PaneContent::Terminal { session: a, .. },
                    PaneContent::Terminal { session: b, .. },
                ) => a == b,
                (a, b) => a == b,
            })
        }) {
            self.select_pane(pane.id);
            return Some(pane);
        }
        if !self.can_attach(axis)
            || matches!(content, PaneContent::Terminal { terminal, .. } if self.tabs.iter().any(|tab|
                tab.root.find(&|pane| pane.terminal() == Some(terminal)).is_some()))
        {
            return None;
        }
        let id = self.next;
        self.next = self.next.checked_add(1)?;
        let pane = Pane {
            id: PaneId(id),
            content,
        };
        if let Some(axis) = axis
            && let Some(tab) = self.active_mut()
        {
            if !tab.root.split(tab.active, pane, axis) {
                return None;
            }
            tab.active = pane.id;
            tab.maximized = None;
        } else {
            self.new_tab(pane);
        }
        Some(pane)
    }

    fn new_tab(&mut self, pane: Pane) {
        let id = TabId(pane.id.0);
        self.tabs.push(Tab {
            id,
            root: Layout::Leaf(pane),
            active: pane.id,
            maximized: None,
        });
        self.selected = Some(id);
    }

    pub fn close_tab(&mut self, id: TabId) -> bool {
        let Some(index) = self.tabs.iter().position(|tab| tab.id == id) else {
            return false;
        };
        self.tabs.remove(index);
        if self.selected == Some(id) {
            self.selected = self
                .tabs
                .get(index.min(self.tabs.len().saturating_sub(1)))
                .map(|tab| tab.id);
        }
        true
    }

    pub fn detach(&mut self, id: PaneId) -> Option<Pane> {
        let tab = self
            .tabs
            .iter_mut()
            .find(|tab| tab.root.depth_of(id).is_some())?;
        let panes = tab.panes();
        let pane = panes.iter().find(|pane| pane.id == id).copied()?;
        if let Some(next) = tab.root.clone().without(id) {
            tab.root = next;
            if tab.active == id {
                tab.active = panes.into_iter().find(|pane| pane.id != id)?.id;
            }
            if tab.maximized == Some(id) {
                tab.maximized = None;
            }
        } else {
            let tab_id = tab.id;
            self.close_tab(tab_id);
        }
        Some(pane)
    }

    pub fn move_to_new_tab(&mut self) -> bool {
        let Some(tab) = self.active_tab() else {
            return false;
        };
        if self.tabs.len() >= MAX_TABS || matches!(tab.root, Layout::Leaf(_)) {
            return false;
        }
        let target = tab.active;
        // Allocate a separate tab identity. A surviving source tab can already own the pane's ID.
        let id = TabId(self.next);
        let Some(next) = self.next.checked_add(1) else {
            return false;
        };
        let Some(pane) = self.detach(target) else {
            return false;
        };
        self.next = next;
        self.tabs.push(Tab {
            id,
            root: Layout::Leaf(pane),
            active: pane.id,
            maximized: None,
        });
        self.selected = Some(id);
        true
    }

    pub fn shift_tab(&mut self, offset: isize) -> bool {
        let Some(index) = self
            .tabs
            .iter()
            .position(|tab| Some(tab.id) == self.selected)
        else {
            return false;
        };
        let target = index.saturating_add_signed(offset);
        if target >= self.tabs.len() || target == index {
            return false;
        }
        self.tabs.swap(index, target);
        true
    }

    pub fn toggle_maximized(&mut self) {
        if let Some(tab) = self.active_mut() {
            tab.maximized = tab.maximized.is_none().then_some(tab.active);
        }
    }

    pub fn resize(&mut self, pivot: PaneId, ratio: f32) -> bool {
        ratio.is_finite()
            && self
                .active_mut()
                .is_some_and(|tab| tab.root.set_ratio(pivot, ratio))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moving_views_preserves_terminal_and_keeps_one_writer() {
        let mut workspace = WorkspaceManager::new(WorkspaceId(1));
        let old = workspace
            .attach(SessionId(1), TerminalId(10), None)
            .unwrap();
        let tab = workspace.active_tab().unwrap().id;
        let second = workspace
            .attach(SessionId(2), TerminalId(20), Some(Axis::Down))
            .unwrap();
        workspace.attach_content(old.content, None);
        assert!(workspace.move_to_new_tab());
        assert_ne!(workspace.active_tab().unwrap().id, tab);
        assert_eq!(workspace.active_pane(), Some(old));
        assert_eq!(workspace.pane_for(second.session().unwrap()), Some(second));
        assert_eq!(workspace.detach(old.id), Some(old));
        assert_eq!(workspace.active_pane(), Some(second));
    }

    #[test]
    fn mixed_content_shares_layout_without_duplicate_views() {
        let mut workspace = WorkspaceManager::new(WorkspaceId(1));
        let terminal = workspace.attach(SessionId(1), TerminalId(1), None).unwrap();
        let conversation = workspace
            .attach_content(
                PaneContent::Conversation(ConversationId(1)),
                Some(Axis::Right),
            )
            .unwrap();
        let document = workspace
            .attach_content(PaneContent::Document(DocumentId(1)), Some(Axis::Down))
            .unwrap();
        assert_eq!(workspace.active_tab().unwrap().panes().len(), 3);
        assert_eq!(
            workspace.attach_content(conversation.content, None),
            Some(conversation)
        );
        assert_eq!(workspace.active_pane(), Some(conversation));
        assert!(workspace.move_to_new_tab());
        assert_eq!(workspace.detach(document.id), Some(document));
        assert_eq!(workspace.pane_for(SessionId(1)), Some(terminal));
        assert_eq!(workspace.attach(SessionId(2), TerminalId(1), None), None);
    }

    #[test]
    fn nesting_is_bounded_and_resize_is_finite() {
        let mut workspace = WorkspaceManager::new(WorkspaceId(1));
        for index in 0..=MAX_DEPTH {
            assert!(
                workspace
                    .attach(
                        SessionId(index as u64),
                        TerminalId(index as u64),
                        Some(Axis::Right)
                    )
                    .is_some()
            );
        }
        assert!(!workspace.can_attach(Some(Axis::Down)));
        let active = workspace.active_pane().unwrap();
        assert!(!workspace.resize(active.id, f32::NAN));
        assert!(workspace.resize(active.id, 3.0));
    }
}
