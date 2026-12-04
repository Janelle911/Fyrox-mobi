// Copyright (c) 2019-present Dmitry Stepanov and Fyrox Engine contributors.
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.

//! Project I/O: save / load scenes on Android storage.
//!
//! For the minimal editor, we store a lightweight JSON snapshot of the
//! scene-core model. Full `.rgs` serialization via Fyrox `Visitor` can be
//! added once the public save API is confirmed.

use crate::editor::EditorState;
use scene_core::{MiniNode, MiniScene};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Serialize, Deserialize, Clone, Debug)]
struct SerializableNode {
    id: scene_core::NodeId,
    name: String,
    parent: Option<scene_core::NodeId>,
    visible: bool,
    transform: scene_core::Transform,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
struct SerializableScene {
    nodes: Vec<SerializableNode>,
}

/// Save the currently open scene to `path` as a JSON snapshot.
pub fn save_scene(editor: &mut EditorState, path: &Path) -> Result<(), String> {
    let scene = editor.scene_editor.scene();
    let nodes: Vec<SerializableNode> = scene
        .nodes()
        .filter(|n| n.id != scene_core::ROOT_ID)
        .map(|n| SerializableNode {
            id: n.id,
            name: n.name.clone(),
            parent: n.parent,
            visible: n.visible,
            transform: n.transform,
        })
        .collect();

    let data = SerializableScene { nodes };
    let json = serde_json::to_string_pretty(&data)
        .map_err(|e| format!("Failed to serialize scene: {e}"))?;
    std::fs::write(path, json).map_err(|e| format!("Failed to write scene: {e}"))?;

    editor.project_path = Some(path.to_path_buf());
    editor.dirty = false;
    Ok(())
}

/// Load a scene from `path`, replacing the current one.
pub fn load_scene(editor: &mut EditorState, path: &Path) -> Result<(), String> {
    let json = std::fs::read_to_string(path).map_err(|e| format!("Failed to read scene: {e}"))?;
    let data: SerializableScene = serde_json::from_str(&json)
        .map_err(|e| format!("Failed to deserialize scene: {e}"))?;

    let mut scene_editor = scene_core::SceneEditor::new();
    for node in &data.nodes {
        scene_editor.add_node(&node.name, node.parent.unwrap_or(scene_core::ROOT_ID));
    }

    editor.scene_editor = scene_editor;
    editor.project_path = Some(path.to_path_buf());
    editor.dirty = false;
    Ok(())
}
