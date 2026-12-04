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

//! Minimal 2D scene editor for Android.
//! - Camera 2D (orthographic)
//! - Add/Remove sprite nodes
//! - Touch to move selected node

use crate::input::handle_touch_event;
use crate::project::{load_scene, save_scene};
use crate::ui::{build_editor_ui, handle_ui_message, EditorUiHandles};
use fyrox::{
    asset::{io::FsResourceIo, manager::ResourceManager},
    core::{
        algebra::{UnitQuaternion, Vector3},
        pool::Handle,
    },
    engine::{
        ApplicationLoopController, Engine, EngineInitParams, GraphicsContext, GraphicsContextParams,
        SerializationContext,
    },
    event::{Event, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop, ControlFlow},
    graph::SceneGraph,
    gui::{
        constructor::new_widget_constructor_container,
        UiNode, UserInterface,
    },
    scene::{
        base::BaseBuilder,
        camera::Camera,
        dim2::sprite::Sprite,
        light::directional::DirectionalLight,
        node::Node,
        Scene,
    },
    graph::Base,
    window::WindowAttributes,
};
use scene_core::{SceneEditor, ROOT_ID};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

pub struct EditorState {
    pub scene_editor: SceneEditor,
    pub engine: Option<Engine>,
    pub scene: Option<Scene>,
    pub fyrox_root: Handle<Node>,
    pub node_map: HashMap<scene_core::NodeId, Handle<Node>>,
    pub project_path: Option<PathBuf>,
    pub ui_root: Handle<UiNode>,
    pub ui_handles: Option<EditorUiHandles>,
    pub dirty: bool,
    pub graphics_initialized: bool,
    pub camera_handle: Handle<Node>,
    pub selected_node: Option<Handle<Node>>,
}

impl EditorState {
    pub fn new() -> Self {
        Self {
            scene_editor: SceneEditor::new(),
            engine: None,
            scene: None,
            fyrox_root: Handle::default(),
            node_map: HashMap::new(),
            project_path: None,
            ui_root: Handle::default(),
            ui_handles: None,
            dirty: false,
            graphics_initialized: false,
            camera_handle: Handle::default(),
            selected_node: None,
        }
    }

    pub fn run(mut self, event_loop: EventLoop<()>) {
        let task_pool = Arc::new(fyrox::core::task::TaskPool::new());
        let serialization_context = Arc::new(SerializationContext::new());
        let mut engine = Engine::new(EngineInitParams {
            graphics_context_params: GraphicsContextParams {
                window_attributes: {
                    let mut attrs = WindowAttributes::default();
                    attrs.title = "FyroxEd Android".to_string();
                    attrs.resizable = true;
                    attrs
                },
                vsync: true,
                msaa_sample_count: None,
                graphics_server_constructor: Default::default(),
                named_objects: false,
            },
            resource_manager: ResourceManager::new(
                Arc::new(FsResourceIo),
                task_pool.clone(),
            ),
            serialization_context,
            task_pool,
            widget_constructors: Arc::new(new_widget_constructor_container()),
            dyn_type_constructors: Default::default(),
        })
        .expect("Failed to create Fyrox engine");

        engine
            .user_interfaces
            .add(UserInterface::new(fyrox::core::algebra::Vector2::new(100.0, 100.0)));

        let mut scene_editor = self.scene_editor;
        let mut engine_opt = Some(engine);
        let mut scene = Some(Scene::new());
        let mut fyrox_root: Handle<Node> = Handle::default();
        let mut node_map: HashMap<scene_core::NodeId, Handle<Node>> = HashMap::new();
        if let Some(s) = scene.as_mut() {
            fyrox_root = s.graph.root();
        }
        node_map.insert(ROOT_ID, fyrox_root);

        // Tạo camera 2D
        let mut camera = Camera::new(BaseBuilder::new());
        camera.set_z_near(0.1);
        camera.set_z_far(1000.0);
        let mut camera_node = Node::new(camera);
        camera_node.local_transform_mut().set_position(Vector3::new(0.0, 0.0, -5.0));
        camera_node.local_transform_mut().set_rotation(UnitQuaternion::identity());
        let camera_handle = scene.as_mut().unwrap().graph.add_node(camera_node);

        // Tạo ánh sáng
        let mut light = DirectionalLight::new(Default::default());
        light.set_intensity(1.0);
        let mut light_node = Node::new(light);
        light_node.local_transform_mut().set_position(Vector3::new(5.0, 10.0, 5.0));
        light_node.local_transform_mut().set_rotation(UnitQuaternion::from_euler_angles(-0.5, 0.5, 0.0));
        let _light_handle = scene.as_mut().unwrap().graph.add_node(light_node);

        // Tạo sprite mẫu đầu tiên
        let mut sprite = Sprite::new(BaseBuilder::new());
        let mut sprite_node = Node::new(sprite);
        sprite_node.local_transform_mut().set_position(Vector3::new(0.0, 0.0, 0.0));
        let sample_handle = scene.as_mut().unwrap().graph.add_node(sprite_node);
        scene.as_mut().unwrap().graph.link_nodes(sample_handle, fyrox_root);
        node_map.insert(1, sample_handle);

        let mut project_path: Option<PathBuf> = None;
        let mut dirty = false;
        let mut graphics_initialized = false;
        let mut ui_handles: Option<EditorUiHandles> = None;

        let ui = engine_opt.as_mut().unwrap().user_interfaces.first_mut();
        ui_handles = Some(build_editor_ui(ui));

        // Wrap state in Arc<Mutex<>> for sharing with event loop closure
        let scene_editor = Arc::new(Mutex::new(scene_editor));
        let engine = Arc::new(Mutex::new(engine_opt));
        let scene = Arc::new(Mutex::new(scene));
        let fyrox_root = Arc::new(Mutex::new(fyx_root));
        let node_map = Arc::new(Mutex::new(node_map));
        let project_path = Arc::new(Mutex::new(project_path));
        let dirty = Arc::new(Mutex::new(dirty));
        let graphics_initialized = Arc::new(Mutex::new(graphics_initialized));
        let ui_handles = Arc::new(Mutex::new(ui_handles));
        let selected_node = Arc::new(Mutex::new(None::<Handle<Node>>));

        let scene_editor_c = scene_editor.clone();
        let engine_c = engine.clone();
        let scene_c = scene.clone();
        let fyrox_root_c = fyrox_root.clone();
        let node_map_c = node_map.clone();
        let project_path_c = project_path.clone();
        let dirty_c = dirty.clone();
        let graphics_initialized_c = graphics_initialized.clone();
        let ui_handles_c = ui_handles.clone();
        let selected_node_c = selected_node.clone();

        let _ = event_loop.run(move |event, event_loop| {
            let mut scene_editor = scene_editor_c.lock().unwrap();
            let mut engine = engine_c.lock().unwrap();
            let mut scene = scene_c.lock().unwrap();
            let mut fyrox_root = fyrox_root_c.lock().unwrap();
            let mut node_map = node_map_c.lock().unwrap();
            let mut project_path = project_path_c.lock().unwrap();
            let mut dirty = dirty_c.lock().unwrap();
            let mut graphics_initialized = graphics_initialized_c.lock().unwrap();
            let mut ui_handles = ui_handles_c.lock().unwrap();
            let mut selected_node = selected_node_c.lock().unwrap();

            handle_event(
                event,
                event_loop,
                &mut engine,
                &mut scene,
                &mut fyrox_root,
                &mut node_map,
                &mut scene_editor,
                &mut project_path,
                &mut dirty,
                &mut graphics_initialized,
                ui_handles.as_mut().unwrap(),
                &mut selected_node,
            );
        });
    }

    pub fn add_node(&mut self, name: &str, parent_id: scene_core::NodeId) -> bool {
        if !self.scene_editor.add_node(name, parent_id).is_some() {
            return false;
        }
        let node_id = self
            .scene_editor
            .scene()
            .nodes()
            .last()
            .map(|n| n.id)
            .unwrap_or(0);
        if let Some(scene) = self.scene.as_mut() {
            let fyrox_parent = self
                .node_map
                .get(&parent_id)
                .copied()
                .unwrap_or(self.fyx_root);
            let mut sprite = Sprite::new(BaseBuilder::new());
            let mut sprite_node = Node::new(sprite);
            sprite_node.local_transform_mut().set_position(Vector3::new(0.0, 0.0, 0.0));
            let fyrox_handle = scene.graph.add_node(sprite_node);
            scene.graph.link_nodes(fyx_handle, fyrox_parent);
            self.node_map.insert(node_id, fyrox_handle);
        }
        self.dirty = true;
        true
    }

    pub fn remove_node(&mut self, id: scene_core::NodeId) -> bool {
        if !self.scene_editor.remove_node(id) {
            return false;
        }
        if let Some(scene) = self.scene.as_mut() {
            for subtree_id in crate::scene_core_subtree_ids(self.scene_editor.scene(), id) {
                if let Some(handle) = self.node_map.remove(&subtree_id) {
                    let _ = scene.graph.remove_node(handle);
                }
            }
        }
        self.dirty = true;
        true
    }

    pub fn rename_node(&mut self, id: scene_core::NodeId, new_name: &str) -> bool {
        self.scene_editor.rename_node(id, new_name)
    }

    pub fn reparent_node(
        &mut self,
        id: scene_core::NodeId,
        new_parent_id: scene_core::NodeId,
    ) -> bool {
        self.scene_editor.reparent(id, new_parent_id)
    }

    pub fn set_transform(
        &mut self,
        id: scene_core::NodeId,
        transform: scene_core::Transform,
    ) -> bool {
        self.scene_editor.set_transform(id, transform)
    }

    pub fn set_visible(&mut self, id: scene_core::NodeId, visible: bool) -> bool {
        self.scene_editor.set_visible(id, visible)
    }

    pub fn undo(&mut self) -> bool {
        self.scene_editor.undo()
    }

    pub fn redo(&mut self) -> bool {
        self.scene_editor.redo()
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn scene_editor(&self) -> &SceneEditor {
        &self.scene_editor
    }

    pub fn save_scene(&mut self, path: &std::path::Path) -> Result<(), String> {
        save_scene(self, path)
    }

    pub fn load_scene(&mut self, path: &std::path::Path) -> Result<(), String> {
        load_scene(self, path)
    }
}

fn handle_event(
    event: Event<()>,
    event_loop: &ActiveEventLoop,
    engine: &mut Option<Engine>,
    scene: &mut Option<Scene>,
    fyrox_root: &mut Handle<Node>,
    node_map: &mut HashMap<scene_core::NodeId, Handle<Node>>,
    scene_editor: &mut SceneEditor,
    project_path: &mut Option<PathBuf>,
    dirty: &mut bool,
    graphics_initialized: &mut bool,
    ui_handles: &mut EditorUiHandles,
    selected_node: &mut Option<Handle<Node>>,
) -> bool {
    match event {
        Event::Resumed => {
            if let Some(engine) = engine.as_mut() {
                if ! *graphics_initialized {
                    let _ = engine.initialize_graphics_context(event_loop);
                    *graphics_initialized = true;
                }
            }
            false
        }
        Event::Suspended => {
            if let Some(engine) = engine.as_mut() {
                if let GraphicsContext::Initialized(_) = &engine.graphics_context {
                    let _ = engine.destroy_graphics_context();
                }
            }
            false
        }
        Event::WindowEvent { event, .. } => match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
                false
            }
            WindowEvent::Resized(size) => {
                if let Some(engine) = engine.as_mut() {
                    let _ = engine.set_frame_size((size.width, size.height));
                }
                false
            }
            WindowEvent::Touch(_) => {
                false
            }
            _ => false,
        },
        Event::AboutToWait => {
            if let Some(engine) = engine.as_mut() {
                if let GraphicsContext::Initialized(_) = &engine.graphics_context {
                    let mut lag = 0.0f32;
                    let _ = engine.handle_os_events(
                        &Event::AboutToWait,
                        1.0 / 60.0,
                        ApplicationLoopController::ActiveEventLoop(event_loop),
                        &mut lag,
                    );
                    let _ = engine.render();
                }
            }
            event_loop.set_control_flow(ControlFlow::Poll);
            false
        }
        _ => false,
    }
}

pub fn scene_core_subtree_ids(scene: &scene_core::MiniScene, root: scene_core::NodeId) -> Vec<scene_core::NodeId> {
    let mut result = Vec::new();
    let mut stack = vec![root];
    while let Some(id) = stack.pop() {
        result.push(id);
        stack.extend(scene.children(id));
    }
    result
}
