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

//! Minimal Android UI layout for the scene editor.
//!
//! Layout (touch-friendly, one-pane, vertical stack):
//! - Top bar: title + action buttons (Add, Remove, Undo, Redo, Save)
//! - Middle: scene tree placeholder (list of node names)
//! - Bottom: inspector placeholder (selected node properties)

use fyrox::core::pool::Handle;
use fyrox::gui::{
    button::ButtonBuilder,
    button::ButtonMessage,
    message::UiMessage,
    stack_panel::StackPanelBuilder,
    text::TextBuilder,
    widget::WidgetBuilder,
    BuildContext, Orientation, UiNode, UserInterface,
};
use scene_core::ROOT_ID;

/// Handles returned by [`build_editor_ui`] so the editor can wire button clicks.
pub struct EditorUiHandles {
    pub root: Handle<UiNode>,
    pub btn_add: Handle<UiNode>,
    pub btn_remove: Handle<UiNode>,
    pub btn_undo: Handle<UiNode>,
    pub btn_redo: Handle<UiNode>,
    pub btn_save: Handle<UiNode>,
    pub lbl_status: Handle<UiNode>,
    pub tree_panel: Handle<UiNode>,
    pub inspector_panel: Handle<UiNode>,
}

/// Build the editor UI. Returns handles so [`crate::editor::EditorState`] can
/// wire button clicks and update labels.
pub fn build_editor_ui(ui: &mut UserInterface) -> EditorUiHandles {
    let ctx = &mut ui.build_ctx();

    // --- Top bar: horizontal stack with title + buttons ---
    let btn_add = ButtonBuilder::new(
        WidgetBuilder::new()
            .with_name("BtnAdd")
            .with_width(70.0)
            .with_height(44.0),
    )
    .with_text("Add")
    .build(ctx);

    let btn_remove = ButtonBuilder::new(
        WidgetBuilder::new()
            .with_name("BtnRemove")
            .with_width(70.0)
            .with_height(44.0),
    )
    .with_text("Remove")
    .build(ctx);

    let btn_undo = ButtonBuilder::new(
        WidgetBuilder::new()
            .with_name("BtnUndo")
            .with_width(70.0)
            .with_height(44.0),
    )
    .with_text("Undo")
    .build(ctx);

    let btn_redo = ButtonBuilder::new(
        WidgetBuilder::new()
            .with_name("BtnRedo")
            .with_width(70.0)
            .with_height(44.0),
    )
    .with_text("Redo")
    .build(ctx);

    let btn_save = ButtonBuilder::new(
        WidgetBuilder::new()
            .with_name("BtnSave")
            .with_width(70.0)
            .with_height(44.0),
    )
    .with_text("Save")
    .build(ctx);

    let lbl_status = TextBuilder::new(
        WidgetBuilder::new()
            .with_name("LblStatus")
            .with_height(30.0),
    )
    .with_text("Ready")
    .build(ctx);

    let top_bar = StackPanelBuilder::new(
        WidgetBuilder::new()
            .with_name("TopBar")
            .with_height(50.0)
            .with_child(btn_add)
            .with_child(btn_remove)
            .with_child(btn_undo)
            .with_child(btn_redo)
            .with_child(btn_save)
            .with_child(lbl_status),
    )
    .with_orientation(Orientation::Horizontal)
    .build(ctx);

    // --- Middle: scene tree placeholder ---
    let tree_panel = StackPanelBuilder::new(
        WidgetBuilder::new()
            .with_name("TreePanel")
            .with_child({
                TextBuilder::new(WidgetBuilder::new().with_name("TreeTitle"))
                    .with_text("Scene Tree")
                    .build(ctx)
            }),
    )
    .with_orientation(Orientation::Vertical)
    .build(ctx);

    // --- Bottom: inspector placeholder ---
    let inspector_panel = StackPanelBuilder::new(
        WidgetBuilder::new()
            .with_name("InspectorPanel")
            .with_child({
                TextBuilder::new(WidgetBuilder::new().with_name("InspectorTitle"))
                    .with_text("Inspector")
                    .build(ctx)
            }),
    )
    .with_orientation(Orientation::Vertical)
    .build(ctx);

    // --- Root: vertical stack containing all panels ---
    let root = StackPanelBuilder::new(
        WidgetBuilder::new()
            .with_name("EditorRoot")
            .with_child(top_bar)
            .with_child(tree_panel)
            .with_child(inspector_panel),
    )
    .with_orientation(Orientation::Vertical)
    .build(ctx);

    EditorUiHandles {
        root: root.to_base(),
        btn_add: btn_add.to_base(),
        btn_remove: btn_remove.to_base(),
        btn_undo: btn_undo.to_base(),
        btn_redo: btn_redo.to_base(),
        btn_save: btn_save.to_base(),
        lbl_status: lbl_status.to_base(),
        tree_panel: tree_panel.to_base(),
        inspector_panel: inspector_panel.to_base(),
    }
}

/// Process UI messages from the editor UI. Returns `true` if the editor state
/// was modified (dirty flag should be set).
pub fn handle_ui_message(
    editor: &mut crate::editor::EditorState,
    handles: &EditorUiHandles,
    message: &UiMessage,
) -> bool {
    if let Some(ButtonMessage::Click) = message.data() {
        let destination = message.destination();
        if destination == handles.btn_add {
            editor.add_node("Node", ROOT_ID);
            return true;
        } else if destination == handles.btn_undo {
            editor.undo();
            return true;
        } else if destination == handles.btn_redo {
            editor.redo();
            return true;
        } else if destination == handles.btn_save {
            if let Some(path) = editor.project_path.clone() {
                let _ = editor.save_scene(&path);
            }
            return true;
        }
    }
    false
}
