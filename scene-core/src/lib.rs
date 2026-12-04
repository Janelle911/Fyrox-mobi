//! Platform-neutral minimal scene editing core.
//!
//! This crate intentionally has no Android, Fyrox UI, rendering, or filesystem
//! dependencies. It is the testable core for a minimal scene editor. Binding
//! this model to Fyrox rendering and `.rgs` serialization is a separate layer.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub type NodeId = u64;

pub const ROOT_ID: NodeId = 0;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Transform {
    pub position: [f32; 3],
    pub rotation_degrees: [f32; 3],
    pub scale: [f32; 3],
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            position: [0.0; 3],
            rotation_degrees: [0.0; 3],
            scale: [1.0; 3],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MiniNode {
    pub id: NodeId,
    pub name: String,
    pub parent: Option<NodeId>,
    pub visible: bool,
    pub transform: Transform,
}

impl MiniNode {
    pub fn new(id: NodeId, name: impl Into<String>, parent: Option<NodeId>) -> Self {
        Self {
            id,
            name: name.into(),
            parent,
            visible: true,
            transform: Transform::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MiniScene {
    nodes: BTreeMap<NodeId, MiniNode>,
    next_id: NodeId,
}

impl Default for MiniScene {
    fn default() -> Self {
        Self::new()
    }
}

impl MiniScene {
    pub fn new() -> Self {
        let mut nodes = BTreeMap::new();
        nodes.insert(ROOT_ID, MiniNode::new(ROOT_ID, "Root", None));
        Self { nodes, next_id: 1 }
    }

    pub fn root(&self) -> NodeId {
        ROOT_ID
    }

    pub fn node(&self, id: NodeId) -> Option<&MiniNode> {
        self.nodes.get(&id)
    }

    fn node_mut(&mut self, id: NodeId) -> Option<&mut MiniNode> {
        self.nodes.get_mut(&id)
    }

    pub fn nodes(&self) -> impl Iterator<Item = &MiniNode> {
        self.nodes.values()
    }

    pub fn children(&self, parent: NodeId) -> Vec<NodeId> {
        self.nodes
            .values()
            .filter(|node| node.parent == Some(parent))
            .map(|node| node.id)
            .collect()
    }

    pub fn allocate_id(&mut self) -> NodeId {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    fn insert_restored(&mut self, node: MiniNode) {
        if node.id != ROOT_ID {
            self.next_id = self.next_id.max(node.id + 1);
        }
        self.nodes.insert(node.id, node);
    }

    fn subtree_ids(&self, root: NodeId) -> BTreeSet<NodeId> {
        let mut result = BTreeSet::new();
        let mut stack = vec![root];

        while let Some(id) = stack.pop() {
            if !result.insert(id) {
                continue;
            }
            stack.extend(self.children(id));
        }

        result
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum SceneCommand {
    AddNode {
        node: MiniNode,
    },
    RemoveSubtree {
        root: NodeId,
        removed: Vec<MiniNode>,
        old_parent: Option<NodeId>,
    },
    Rename {
        id: NodeId,
        old_name: String,
        new_name: String,
    },
    Reparent {
        id: NodeId,
        old_parent: Option<NodeId>,
        new_parent: Option<NodeId>,
    },
    SetTransform {
        id: NodeId,
        old_transform: Transform,
        new_transform: Transform,
    },
    SetVisible {
        id: NodeId,
        old_visible: bool,
        new_visible: bool,
    },
}

#[derive(Debug, Clone)]
pub struct SceneEditor {
    scene: MiniScene,
    selection: BTreeSet<NodeId>,
    undo_stack: Vec<SceneCommand>,
    redo_stack: Vec<SceneCommand>,
    dirty: bool,
}

impl Default for SceneEditor {
    fn default() -> Self {
        Self::new()
    }
}

impl SceneEditor {
    pub fn new() -> Self {
        Self {
            scene: MiniScene::new(),
            selection: BTreeSet::new(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            dirty: false,
        }
    }

    pub fn scene(&self) -> &MiniScene {
        &self.scene
    }

    pub fn selection(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.selection.iter().copied()
    }

    pub fn dirty(&self) -> bool {
        self.dirty
    }

    pub fn mark_saved(&mut self) {
        self.dirty = false;
    }

    pub fn select(&mut self, id: NodeId) {
        if self.scene.node(id).is_some() {
            self.selection.clear();
            self.selection.insert(id);
        }
    }

    pub fn clear_selection(&mut self) {
        self.selection.clear();
    }

    pub fn add_node(&mut self, name: impl Into<String>, parent: NodeId) -> Option<NodeId> {
        if self.scene.node(parent).is_none() {
            return None;
        }

        let id = self.scene.allocate_id();
        let node = MiniNode::new(id, name, Some(parent));
        self.apply(SceneCommand::AddNode { node })?;
        Some(id)
    }

    pub fn remove_node(&mut self, id: NodeId) -> bool {
        if id == ROOT_ID || self.scene.node(id).is_none() {
            return false;
        }

        let ids = self.scene.subtree_ids(id);
        let mut removed: Vec<MiniNode> = ids
            .iter()
            .filter_map(|id| self.scene.node(*id).cloned())
            .collect();
        removed.sort_by_key(|node| node.id);

        let old_parent = self.scene.node(id).and_then(|node| node.parent);

        self.apply(SceneCommand::RemoveSubtree {
            root: id,
            removed,
            old_parent,
        })
        .is_some()
    }

    pub fn rename_node(&mut self, id: NodeId, new_name: impl Into<String>) -> bool {
        let new_name = new_name.into();
        let Some(node) = self.scene.node(id) else {
            return false;
        };
        let old_name = node.name.clone();
        if old_name == new_name {
            return true;
        }

        self.apply(SceneCommand::Rename {
            id,
            old_name,
            new_name,
        })
        .is_some()
    }

    pub fn reparent(&mut self, id: NodeId, new_parent: NodeId) -> bool {
        if id == ROOT_ID || id == new_parent {
            return false;
        }
        if self.scene.node(id).is_none() || self.scene.node(new_parent).is_none() {
            return false;
        }
        if self.scene.subtree_ids(id).contains(&new_parent) {
            return false;
        }

        let old_parent = self.scene.node(id).and_then(|node| node.parent);
        if old_parent == Some(new_parent) {
            return true;
        }

        self.apply(SceneCommand::Reparent {
            id,
            old_parent,
            new_parent: Some(new_parent),
        })
        .is_some()
    }

    pub fn set_transform(&mut self, id: NodeId, new_transform: Transform) -> bool {
        let Some(node) = self.scene.node(id) else {
            return false;
        };
        let old_transform = node.transform;
        if old_transform == new_transform {
            return true;
        }

        self.apply(SceneCommand::SetTransform {
            id,
            old_transform,
            new_transform,
        })
        .is_some()
    }

    pub fn set_visible(&mut self, id: NodeId, visible: bool) -> bool {
        let Some(node) = self.scene.node(id) else {
            return false;
        };
        let old_visible = node.visible;
        if old_visible == visible {
            return true;
        }

        self.apply(SceneCommand::SetVisible {
            id,
            old_visible,
            new_visible: visible,
        })
        .is_some()
    }

    pub fn undo(&mut self) -> bool {
        let Some(command) = self.undo_stack.pop() else {
            return false;
        };
        self.undo_apply(&command);
        self.redo_stack.push(command);
        self.dirty = true;
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(command) = self.redo_stack.pop() else {
            return false;
        };
        self.redo_apply(&command);
        self.undo_stack.push(command);
        self.dirty = true;
        true
    }

    fn apply(&mut self, command: SceneCommand) -> Option<()> {
        self.redo_apply(&command);
        self.undo_stack.push(command);
        self.redo_stack.clear();
        self.dirty = true;
        Some(())
    }

    fn redo_apply(&mut self, command: &SceneCommand) {
        match command {
            SceneCommand::AddNode { node } => {
                self.scene.insert_restored(node.clone());
            }
            SceneCommand::RemoveSubtree { root, .. } => {
                let ids = self.scene.subtree_ids(*root);
                for id in ids.into_iter().rev() {
                    self.scene.nodes.remove(&id);
                }
                self.selection
                    .retain(|id| self.scene.nodes.contains_key(id));
            }
            SceneCommand::Rename { id, new_name, .. } => {
                if let Some(node) = self.scene.node_mut(*id) {
                    node.name = new_name.clone();
                }
            }
            SceneCommand::Reparent { id, new_parent, .. } => {
                if let Some(node) = self.scene.node_mut(*id) {
                    node.parent = *new_parent;
                }
            }
            SceneCommand::SetTransform {
                id, new_transform, ..
            } => {
                if let Some(node) = self.scene.node_mut(*id) {
                    node.transform = *new_transform;
                }
            }
            SceneCommand::SetVisible {
                id, new_visible, ..
            } => {
                if let Some(node) = self.scene.node_mut(*id) {
                    node.visible = *new_visible;
                }
            }
        }
    }

    fn undo_apply(&mut self, command: &SceneCommand) {
        match command {
            SceneCommand::AddNode { node } => {
                let ids = self.scene.subtree_ids(node.id);
                for id in ids.into_iter().rev() {
                    self.scene.nodes.remove(&id);
                }
                self.selection
                    .retain(|id| self.scene.nodes.contains_key(id));
            }
            SceneCommand::RemoveSubtree { removed, .. } => {
                for node in removed {
                    self.scene.insert_restored(node.clone());
                }
            }
            SceneCommand::Rename { id, old_name, .. } => {
                if let Some(node) = self.scene.node_mut(*id) {
                    node.name = old_name.clone();
                }
            }
            SceneCommand::Reparent { id, old_parent, .. } => {
                if let Some(node) = self.scene.node_mut(*id) {
                    node.parent = *old_parent;
                }
            }
            SceneCommand::SetTransform {
                id, old_transform, ..
            } => {
                if let Some(node) = self.scene.node_mut(*id) {
                    node.transform = *old_transform;
                }
            }
            SceneCommand::SetVisible {
                id, old_visible, ..
            } => {
                if let Some(node) = self.scene.node_mut(*id) {
                    node.visible = *old_visible;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_rename_transform_and_undo_redo() {
        let mut editor = SceneEditor::new();
        let id = editor.add_node("Cube", ROOT_ID).unwrap();

        assert_eq!(editor.scene().node(id).unwrap().name, "Cube");

        assert!(editor.rename_node(id, "Box"));
        assert_eq!(editor.scene().node(id).unwrap().name, "Box");

        let transform = Transform {
            position: [1.0, 2.0, 3.0],
            rotation_degrees: [0.0, 90.0, 0.0],
            scale: [2.0, 2.0, 2.0],
        };
        assert!(editor.set_transform(id, transform));
        assert_eq!(editor.scene().node(id).unwrap().transform, transform);

        assert!(editor.undo());
        assert_eq!(
            editor.scene().node(id).unwrap().transform,
            Transform::default()
        );

        assert!(editor.redo());
        assert_eq!(editor.scene().node(id).unwrap().transform, transform);
    }

    #[test]
    fn remove_and_restore_subtree() {
        let mut editor = SceneEditor::new();
        let parent = editor.add_node("Parent", ROOT_ID).unwrap();
        let child = editor.add_node("Child", parent).unwrap();
        let grandchild = editor.add_node("Grandchild", child).unwrap();

        assert!(editor.remove_node(parent));
        assert!(editor.scene().node(parent).is_none());
        assert!(editor.scene().node(child).is_none());
        assert!(editor.scene().node(grandchild).is_none());

        assert!(editor.undo());
        assert!(editor.scene().node(parent).is_some());
        assert_eq!(editor.scene().node(child).unwrap().parent, Some(parent));
        assert_eq!(editor.scene().node(grandchild).unwrap().parent, Some(child));

        assert!(editor.redo());
        assert!(editor.scene().node(parent).is_none());
    }

    #[test]
    fn rejects_cycle_reparenting() {
        let mut editor = SceneEditor::new();
        let parent = editor.add_node("Parent", ROOT_ID).unwrap();
        let child = editor.add_node("Child", parent).unwrap();

        assert!(!editor.reparent(parent, child));
        assert_eq!(editor.scene().node(parent).unwrap().parent, Some(ROOT_ID));
    }
}
