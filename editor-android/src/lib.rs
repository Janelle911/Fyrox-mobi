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

//! Minimal Fyrox scene editor for Android.

#![cfg(target_os = "android")]

mod editor;
mod input;
mod project;
mod ui;

pub use editor::scene_core_subtree_ids;

use crate::editor::EditorState;
use fyrox::core::io;
use fyrox::platform::android::EventLoopBuilderExtAndroid;

/// Android NativeActivity entrypoint used by `cargo-apk`.
#[no_mangle]
fn android_main(app: fyrox::platform::android::activity::AndroidApp) {
    fyrox::core::log::Log::set_file_name("fyroxed-android.log");

    io::ANDROID_APP
        .set(app.clone())
        .expect("ANDROID_APP cannot be set twice.");

    let event_loop = fyrox::event_loop::EventLoopBuilder::new()
        .with_android_app(app)
        .build()
        .expect("Failed to create Android event loop");

    let mut editor = EditorState::new();
    editor.run(event_loop);
}
