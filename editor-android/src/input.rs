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

//! Touch input mapping for the Android editor.
//!
//! Maps raw touch events to scene-editing commands.

use crate::editor::EditorState;
use fyrox::event::WindowEvent;

/// Handle a touch-related window event and translate it into editor commands.
///
/// Returns `true` if the event was consumed by the editor.
pub fn handle_touch_event(
    _editor: &mut EditorState,
    _event: &WindowEvent,
) -> bool {
    // TODO: implement hit-testing against the scene graph so that:
    // - single tap selects a node
    // - drag moves the selected node (transform)
    // - two-finger pinch zooms the camera
    // - long press opens context menu
    false
}
