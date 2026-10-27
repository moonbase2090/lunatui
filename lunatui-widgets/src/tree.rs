// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use std::collections::HashSet;
use std::hash::Hash;

/// One node in a tree.
///
/// Each node owns its label and children. Identifiers need to be unique among siblings; a full
/// path of identifiers distinguishes nodes in separate branches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeItem<Id> {
    id: Id,
    label: String,
    children: Vec<Self>,
}

impl<Id> TreeItem<Id> {
    /// Creates a leaf node.
    #[must_use]
    pub fn new(id: Id, label: impl Into<String>) -> Self {
        Self {
            id,
            label: label.into(),
            children: Vec::new(),
        }
    }

    /// Replaces this node's children.
    #[must_use]
    pub fn with_children(mut self, children: impl IntoIterator<Item = Self>) -> Self {
        self.children = children.into_iter().collect();
        self
    }

    /// This node's identifier.
    #[must_use]
    pub const fn id(&self) -> &Id {
        &self.id
    }

    /// This node's displayed label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Child nodes in display order.
    #[must_use]
    pub fn children(&self) -> &[Self] {
        &self.children
    }

    /// Whether this node has children.
    #[must_use]
    pub fn is_branch(&self) -> bool {
        !self.children.is_empty()
    }
}

/// Selection, expansion, and scroll state for a tree.
///
/// Selection and expansion use identifier paths from the root, so repeated identifiers in
/// different branches remain distinct. The application owns this state across frames and maps
/// keymap commands to its navigation methods.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeState<Id: Eq + Hash> {
    selected: Option<Vec<Id>>,
    opened: HashSet<Vec<Id>>,
    offset: usize,
}

impl<Id: Eq + Hash> Default for TreeState<Id> {
    fn default() -> Self {
        Self {
            selected: None,
            opened: HashSet::new(),
            offset: 0,
        }
    }
}

impl<Id: Clone + Eq + Hash> TreeState<Id> {
    /// The selected node's identifier path, if any.
    #[must_use]
    pub fn selected(&self) -> Option<&[Id]> {
        self.selected.as_deref()
    }

    /// Selects a node by its identifier path. `None` clears selection.
    pub fn select(&mut self, path: Option<Vec<Id>>) {
        self.selected = path;
    }

    /// Identifier paths for expanded branches.
    #[must_use]
    pub fn opened(&self) -> &HashSet<Vec<Id>> {
        &self.opened
    }

    /// Expands the branch at `path`.
    pub fn open(&mut self, path: impl IntoIterator<Item = Id>) {
        self.opened.insert(path.into_iter().collect());
    }

    /// Collapses the branch at `path`.
    pub fn close(&mut self, path: &[Id]) {
        self.opened.remove(path);
    }

    /// Opens or closes the selected branch. Returns whether it was a branch in `items`.
    pub fn toggle_selected(&mut self, items: &[TreeItem<Id>]) -> bool {
        let Some(path) = self.selected.as_deref() else {
            return false;
        };
        let Some(item) = find_item(items, path) else {
            return false;
        };
        if !item.is_branch() {
            return false;
        }
        if !self.opened.remove(path) {
            self.opened.insert(path.to_vec());
        }
        true
    }

    /// Selects the next visible node, stopping at the last node.
    ///
    /// Returns whether the selection changed.
    pub fn select_next(&mut self, items: &[TreeItem<Id>]) -> bool {
        self.move_selection(items, false)
    }

    /// Selects the previous visible node, stopping at the first node.
    ///
    /// Returns whether the selection changed.
    pub fn select_previous(&mut self, items: &[TreeItem<Id>]) -> bool {
        self.move_selection(items, true)
    }

    /// Handles a Down key by selecting the next visible node.
    pub fn key_down(&mut self, items: &[TreeItem<Id>]) -> bool {
        self.select_next(items)
    }

    /// Handles an Up key by selecting the previous visible node.
    pub fn key_up(&mut self, items: &[TreeItem<Id>]) -> bool {
        self.select_previous(items)
    }

    /// Opens the selected branch.
    ///
    /// Returns whether the tree changed.
    pub fn key_right(&mut self, items: &[TreeItem<Id>]) -> bool {
        let Some(path) = self.selected.as_deref() else {
            return false;
        };
        let Some(item) = find_item(items, path) else {
            return false;
        };
        if !item.is_branch() {
            return false;
        }
        self.opened.insert(path.to_vec())
    }

    /// Closes the selected branch, or selects its parent when it is already closed.
    ///
    /// Returns whether the tree changed.
    pub fn key_left(&mut self, items: &[TreeItem<Id>]) -> bool {
        let Some(path) = self.selected.as_deref() else {
            return false;
        };
        if find_item(items, path).is_none() {
            return false;
        }
        if self.opened.remove(path) {
            return true;
        }
        if path.len() <= 1 {
            return false;
        }
        self.selected = Some(path[..path.len() - 1].to_vec());
        true
    }

    /// First visible row to render.
    #[must_use]
    pub const fn offset(&self) -> usize {
        self.offset
    }

    /// Sets the first visible row to render.
    pub fn set_offset(&mut self, offset: usize) {
        self.offset = offset;
    }

    fn move_selection(&mut self, items: &[TreeItem<Id>], previous: bool) -> bool {
        let mut rows = Vec::new();
        visible_paths(items, &self.opened, &mut Vec::new(), &mut rows);
        if rows.is_empty() {
            let changed = self.selected.is_some();
            self.selected = None;
            return changed;
        }
        let current = self
            .selected
            .as_ref()
            .and_then(|selected| rows.iter().position(|path| path == selected));
        let next = match (current, previous) {
            (Some(index), true) => index.saturating_sub(1),
            (Some(index), false) => index.saturating_add(1).min(rows.len() - 1),
            (None, _) => 0,
        };
        let selected = Some(rows[next].clone());
        let changed = self.selected != selected;
        self.selected = selected;
        changed
    }
}

fn find_item<'a, Id: Eq>(items: &'a [TreeItem<Id>], path: &[Id]) -> Option<&'a TreeItem<Id>> {
    let (first, rest) = path.split_first()?;
    let item = items.iter().find(|item| &item.id == first)?;
    if rest.is_empty() {
        Some(item)
    } else {
        find_item(&item.children, rest)
    }
}

fn visible_paths<Id: Clone + Eq + Hash>(
    items: &[TreeItem<Id>],
    opened: &HashSet<Vec<Id>>,
    path: &mut Vec<Id>,
    rows: &mut Vec<Vec<Id>>,
) {
    for item in items {
        path.push(item.id.clone());
        rows.push(path.clone());
        if opened.contains(path) {
            visible_paths(&item.children, opened, path, rows);
        }
        path.pop();
    }
}

#[cfg(test)]
mod tests {
    use super::{TreeItem, TreeState};

    fn sample_tree() -> Vec<TreeItem<&'static str>> {
        vec![
            TreeItem::new("root", "Root")
                .with_children([TreeItem::new("one", "One"), TreeItem::new("two", "Two")]),
            TreeItem::new("other", "Other"),
        ]
    }

    #[test]
    fn navigation_uses_open_branches_and_stops_at_the_ends() {
        let items = sample_tree();
        let mut state = TreeState::default();
        state.open(["root"]);

        state.select_next(&items);
        assert_eq!(state.selected(), Some(["root"].as_slice()));
        state.select_next(&items);
        assert_eq!(state.selected(), Some(["root", "one"].as_slice()));
        state.select_next(&items);
        assert_eq!(state.selected(), Some(["root", "two"].as_slice()));
        state.select_next(&items);
        assert_eq!(state.selected(), Some(["other"].as_slice()));
        state.select_next(&items);
        assert_eq!(state.selected(), Some(["other"].as_slice()));

        state.select_previous(&items);
        assert_eq!(state.selected(), Some(["root", "two"].as_slice()));
    }

    #[test]
    fn toggling_a_selected_branch_changes_visible_navigation() {
        let items = sample_tree();
        let mut state = TreeState::default();
        state.open(["root"]);
        state.select(Some(vec!["root".into()]));

        assert!(state.toggle_selected(&items));
        assert!(!state.opened().contains(&vec!["root"]));
        state.select_next(&items);
        assert_eq!(state.selected(), Some(["other"].as_slice()));
        assert!(!state.toggle_selected(&items));
    }

    #[test]
    fn arrow_keys_open_close_and_move_to_parents() {
        let items = sample_tree();
        let mut state = TreeState::default();
        state.select(Some(vec!["root"]));

        assert!(state.key_right(&items));
        assert!(!state.key_right(&items));
        assert!(state.key_down(&items));
        assert_eq!(state.selected(), Some(["root", "one"].as_slice()));
        assert!(state.key_left(&items));
        assert_eq!(state.selected(), Some(["root"].as_slice()));
        assert!(state.key_left(&items));
        assert!(!state.key_left(&items));
        assert!(state.key_right(&items));
    }

    #[test]
    fn identifier_paths_distinguish_repeated_ids_in_different_branches() {
        let items = vec![
            TreeItem::new("left", "Left").with_children([TreeItem::new("item", "Left item")]),
            TreeItem::new("right", "Right").with_children([TreeItem::new("item", "Right item")]),
        ];
        let mut state = TreeState::default();
        state.open(["left"]);
        state.open(["right"]);
        state.select(Some(vec!["right", "item"]));
        state.select_next(&items);
        state.select_next(&items);
        state.select_next(&items);
        state.select_next(&items);

        assert_eq!(state.selected(), Some(["right", "item"].as_slice()));
        assert!(state.opened().contains(&vec!["right"]));
    }
}
