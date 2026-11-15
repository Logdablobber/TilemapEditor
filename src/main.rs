#![windows_subsystem = "console"]

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{ Arc, LazyLock };
use std::fmt::Debug;

use iced::advanced::Widget;
use iced::theme::Custom;
use iced::window::Settings;
use iced::{ Element, Length, Renderer, Size, Subscription, Task, Theme, keyboard };
use iced::widget::{ Id, Space, Stack, column, pane_grid, row, themer };
use iced_anim::{ Animated, Easing };
use pathdiff::diff_paths;

use include_assets::{ NamedArchive, include_dir };
use crate::brush::tile_brush::{ DefaultBrush, FillBrush, TileBrush };
use crate::object_selection::ObjectSelection;
use crate::serialization::tilemap_serializer::{ deserialize, serialize };
use crate::states::state_manager::StateManager;
use crate::tile_selection::{ TileSelection, TileSelectionPoint };
use crate::tilemap::tilemap_world::TilemapWorld;
use crate::tilesets::tileset::TilesetData;
use crate::updating::animation::AnimationEvent;
use crate::updating::dialog::DialogsEvent;
use crate::updating::input::InputEvent;
use crate::updating::objects::ObjectEvent;
use crate::updating::pane::PaneEvent;
use crate::updating::state::StateEvent;
use crate::updating::tilemap::TilemapEvent;
use crate::updating::tileset::TilesetEvent;
use crate::updating::world::WorldEvent;
use crate::utils::assets::Assets;
use crate::utils::{ globals, id };
use crate::widgets::dialog_panel::{ self, Dialog };
use crate::widgets::primitives::custom_container::{ extruded_container, white_inset_container };
use crate::widgets::primitives::nav_area::nav_area;
use crate::widgets::sidebar::SidebarPane;
use crate::widgets::tilemap_canvas::{ MapSelectionState, TilemapCanvas };
use crate::widgets::tileset::tileset_canvas::TilesetSelection;
use crate::widgets::{ brush_selector, sidebar, toolbar };

mod tilesets;
mod utils;
mod serialization;
mod primitives;
mod states;
mod widgets;
mod tilemap;
mod mouse_state;
mod tile_selection;
mod object_selection;
mod updating;
mod brush;

static ARCHIVE: LazyLock<NamedArchive> = LazyLock::new(||
    NamedArchive::load(include_dir!("./src/Assets/", compression = "zstd", level = 10))
);
static ASSETS: LazyLock<Assets> = LazyLock::new(|| Assets::init());

fn main() -> iced::Result {
    let settings = Settings {
        min_size: Some(Size::new(650.0, 480.0)),

        ..Default::default()
    };

    log!("Booting");

    let font = ARCHIVE.get("W95F.otf").unwrap();

    iced::application(Editor::default, Editor::update, Editor::view)
        .subscription(key_subscription)
        .font(font)
        .default_font(globals::FONT)
        .title("Entropy Editor")
        .window(settings)
        .antialiasing(false)
        .run()
}

struct Editor {
    world: Rc<RefCell<TilemapWorld>>,
    theme: Theme,

    sidebar_width: f32,
    sidebar_padding: f32,
    sidebar_open: bool,
    sidebar_offset: Animated<f32>,
    sidebar_state: pane_grid::State<SidebarPane>,

    toolbar_width: f32,

    tile_selection: TileSelection,
    tileset_selection: TilesetSelection,
    map_selection: MapSelectionState,

    obj_selection: ObjectSelection,

    state_manager: StateManager,
    current_dialog: Option<Box<dyn Dialog>>,

    editing_world: bool,
    current_depth: i32,

    brushes: Vec<Box<dyn TileBrush>>,
    selected_brush: usize,
    brush_selector_open: bool,
    brush_icon_rotation: Animated<f32>,

    copy_buffer: Vec<TileSelectionPoint>,
}

impl Default for Editor {
    fn default() -> Self {
        Self {
            world: Default::default(),
            theme: Theme::Custom(Arc::new(Custom::new("win95".into(), globals::PALETTE))),

            sidebar_width: 300.0,
            sidebar_padding: 10.0,
            sidebar_open: true,
            sidebar_offset: Animated::transition(0.0, Easing::EASE_IN_OUT),
            sidebar_state: {
                let (mut state, first_pane) = pane_grid::State::new(SidebarPane::Layers);

                state.split(pane_grid::Axis::Horizontal, first_pane, SidebarPane::Secondary);

                state
            },

            toolbar_width: 40.0,

            // TODO: Move these to TilemapWorld as non-serialized values
            tile_selection: Default::default(),
            tileset_selection: Default::default(),
            map_selection: Default::default(),

            obj_selection: Default::default(),

            current_dialog: Default::default(),
            state_manager: StateManager::new(100),

            editing_world: false,
            current_depth: 0,

            brushes: vec![Box::new(DefaultBrush {}), Box::new(FillBrush {})],
            selected_brush: 0,
            brush_selector_open: false,
            brush_icon_rotation: Animated::transition(0.0, Easing::LINEAR).very_quick(),

            copy_buffer: vec![],
        }
    }
}

fn key_subscription(_editor: &Editor) -> Subscription<Message> {
    keyboard::listen().map(|event| Message::Input(InputEvent::KeyEvent(event)))
}

#[derive(Debug, Clone)]
pub enum Message {
    Input(InputEvent),
    Tileset(TilesetEvent),
    Tilemap(TilemapEvent),
    World(WorldEvent),
    State(StateEvent),
    Dialog(DialogsEvent),
    Animation(AnimationEvent),
    Pane(PaneEvent),
    Object(ObjectEvent),
    None,
}

impl Editor {
    // these are split up by update type
    // each update method is in the updating folder
    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Input(event) => {
                return self.update_input(event);
            }

            Message::Tilemap(event) => {
                return self.update_tilemap(event);
            }

            Message::Tileset(event) => {
                return self.update_tileset(event);
            }

            Message::State(event) => {
                return self.update_state(event);
            }

            Message::Dialog(event) => {
                return self.update_dialog(event);
            }

            Message::World(event) => {
                return self.update_world(event);
            }

            Message::Animation(event) => {
                return self.update_animation(event);
            }

            Message::Pane(event) => {
                return self.update_pane(event);
            }

            Message::Object(event) => {
                return self.update_objects(event);
            }
            _ => {}
        }

        Task::none()
    }

    fn view(&self) -> Element<'_, Message, Theme, Renderer> {
        let tilemap_canvas = Box::new(
            TilemapCanvas::view(
                Id::new("tilemap canvas"),
                self.world.clone(),
                self.tile_selection.clone(),
                self.map_selection.clone(),
                self.obj_selection.clone(),
                self.editing_world
            )
        );

        let content_offset = self.sidebar_width + self.sidebar_padding * 2.0;

        let mut content: Vec<Element<'_, Message, Theme, Renderer>> = vec![
            extruded_container(
                column![
                    Space::new().height(globals::PIXEL_SIZE * 20.0),
                    row([
                        sidebar::view(
                            self.editing_world,
                            self.world.clone(),
                            &self.map_selection,
                            &self.tileset_selection,
                            &self.obj_selection,
                            &self.sidebar_state,
                            self.sidebar_width,
                            self.sidebar_padding
                        ),

                        white_inset_container(
                            nav_area(tilemap_canvas as Box<dyn Widget<Message, Theme, Renderer>>)
                                .id(Id::new("tilemap"))
                                .zoom_threshold(globals::ZOOM_THRESHOLD)
                                .on_threshold(|direction|
                                    Message::World(WorldEvent::OverThreshold(direction))
                                )
                        )
                            .width(Length::Fill)
                            .height(Length::Fill)
                            .clip(true)
                            .into(),
                    ])
                        .width(Length::Fill)
                        .height(Length::Fill)
                ]
                    .width(Length::Fill)
                    .height(Length::Fill)
            )
                .padding(globals::PIXEL_SIZE * 2.0)
                .width(Length::Fill)
                .height(Length::Fill)
                .clip(true)
                .into()
        ];

        if let Some(current_dialog) = &self.current_dialog {
            content.push(dialog_panel::view(current_dialog.title(), current_dialog.as_ref()));
        }

        if self.brush_selector_open {
            content.push(
                brush_selector::view(
                    &self.brushes,
                    self.selected_brush,
                    content_offset +
                        *self.sidebar_offset.value() +
                        self.toolbar_width +
                        self.sidebar_padding,
                    self.sidebar_padding,
                    self.toolbar_width
                )
            );
        }

        themer(
            Some(self.theme.clone()),

            Stack::from_vec(content).width(Length::Fill).height(Length::Fill)
        ).into()
    }

    fn toggle_sidebar(&mut self) {
        self.sidebar_open = !self.sidebar_open;

        if self.sidebar_open {
            self.sidebar_offset.set_target(0.0);
            log!("Opened Sidebar");
        } else {
            self.sidebar_offset.set_target(-(self.sidebar_width + self.sidebar_padding * 2.0));
            log!("Closed Sidebar");
        }
    }

    fn load_world(&mut self, world: TilemapWorld) -> Message {
        self.state_manager = StateManager::new(100);
        self.world = Rc::new(RefCell::new(world));

        let world = self.world.borrow();

        self.state_manager.save_state(&world);

        let selected_id;

        if let Some(first_map) = world.tilemaps.first() {
            selected_id = Some(first_map.id);
        } else {
            selected_id = None;
        }

        self.map_selection = MapSelectionState { selected_map: selected_id, selected_layer: None };
        self.tile_selection = TileSelection::default();
        self.current_dialog = None;
        self.sidebar_open = true;
        self.tileset_selection = TilesetSelection::default();

        Message::Tilemap(TilemapEvent::SetBrushIndex(0))
    }

    fn new_world(&mut self) -> Message {
        let world = TilemapWorld::new(globals::DEFAULT_MAP_WIDTH, globals::DEFAULT_MAP_HEIGHT);

        self.load_world(world)
    }

    pub fn load(&mut self) -> Option<Task<Message>> {
        let file = pick_file!(("Tilemap", &["etm"]));

        if let Some(load_file) = file {
            let _ = std::env::set_current_dir(load_file.parent().unwrap());

            let mut world = deserialize(load_file.as_path()).unwrap();

            let tasks = world.init().chain(Task::done(self.load_world(world)));

            return Some(tasks);
        }

        return None;
    }

    pub fn save(&self, to_existing: bool) -> Result<(), Box<dyn std::error::Error>> {
        let mut world = self.world.borrow_mut();

        if to_existing && let Some(ref existing_path) = world.save_path {
            serialize(&world, existing_path)?;
        } else {
            let file = save_file!(("Tilemap", &["etm"]));

            if let Some(save_file) = file {
                serialize(world.set_save_path(save_file.clone()), &save_file)?;
            }
        }

        Ok(())
    }
}

fn load_tileset(local_path: Option<&PathBuf>) -> Option<TilesetData> {
    let file = pick_file!(("Tileset", globals::TILESET_FILE_FORMATS));

    if let Some(load_file) = file {
        let path = if let Some(local) = local_path {
            diff_paths(&load_file, local.parent().unwrap()).unwrap()
        } else {
            PathBuf::from(load_file.to_str().unwrap())
        };

        let data = TilesetData::new(
            load_file.file_stem().unwrap().to_str().unwrap().to_string(),
            id::unique(),
            Some(path),
            globals::DEFAULT_TILE_WIDTH as u32,
            globals::DEFAULT_TILE_HEIGHT as u32,
            0,
            vec![]
        );

        return Some(data);
    }

    return None;
}