use std::{ cell::RefCell, rc::Rc };

use iced::{
    Element,
    Length,
    Padding,
    Renderer,
    widget::{ PaneGrid, Space, column, container, pane_grid::{ self }, row, svg },
};

use crate::{
    ASSETS,
    Message,
    object_selection::ObjectSelection,
    theme::Theme,
    tilemap::{ layer_definition::LayerType, tilemap_world::TilemapWorld },
    updating::{
        dialog::DialogsEvent::{
            OpenLayerDialog,
            OpenObjectDialog,
            OpenSaveDialog,
            OpenSettingsDialog,
            OpenTilesetDialog,
        },
        pane::PaneEvent,
        world::WorldEvent,
    },
    utils::globals,
    widgets::{
        layer_selector,
        objects::template_selector,
        primitives::{
            custom_container::{ custom_container, inset_content_container },
            default_button::default_button,
            nav_area::nav_area,
        },
        property_editor::{ property::HasProperties, property_editor },
        tilemap_canvas::MapSelectionState,
        tileset::{ tileset_canvas::{ TilesetCanvas, TilesetSelection }, tileset_selector },
    },
};

pub enum SidebarPane {
    Layers,
    Secondary,
}

pub fn view<'a>(
    editing_world: bool,
    world: Rc<RefCell<TilemapWorld>>,
    map_selection: &MapSelectionState,
    tileset_selection: &TilesetSelection,
    obj_selection: &ObjectSelection,
    sidebar_state: &'a pane_grid::State<SidebarPane>,
    width: f32,
    padding: f32,
    theme: &Theme
) -> Element<'a, Message, Theme, Renderer> {
    container(
        column![
            row([
                default_button(svg(ASSETS.svgs["menu-burger"].clone()).width(Length::Fill))
                    .on_press(Message::Dialog(OpenSettingsDialog))
                    .into(),

                default_button(svg(ASSETS.svgs["disk"].clone()).width(Length::Fill))
                    .on_press(Message::Dialog(OpenSaveDialog))
                    .into(),

                default_button(svg(ASSETS.svgs["apps"].clone()).width(Length::Fill))
                    .on_press(Message::Dialog(OpenTilesetDialog))
                    .into(),

                default_button(svg(ASSETS.svgs["layers"].clone()).width(Length::Fill))
                    .on_press(Message::Dialog(OpenLayerDialog))
                    .into(),

                default_button(svg(ASSETS.svgs["layers"].clone()).width(Length::Fill))
                    .on_press(Message::Dialog(OpenObjectDialog))
                    .into(),

                default_button(svg(ASSETS.svgs["add"].clone()).width(Length::Fill))
                    .on_press(Message::World(WorldEvent::AddTilemap))
                    .into(),
            ]).height(Length::Fixed(30.0)),

            Space::new().height(10.0),

            get_sidebar_content(
                editing_world,
                world,
                map_selection,
                tileset_selection,
                obj_selection,
                sidebar_state,
                theme
            )
        ]
    )
        .padding(Padding::new(10.0 + padding).right(10.0))
        .width(Length::Fixed(width))
        .height(Length::Fill)
        .into()
}

fn get_sidebar_content<'a>(
    editing_world: bool,
    world: Rc<RefCell<TilemapWorld>>,
    map_selection: &MapSelectionState,
    tileset_selection: &TilesetSelection,
    obj_selection: &ObjectSelection,
    sidebar_state: &'a pane_grid::State<SidebarPane>,
    theme: &Theme
) -> Element<'a, Message, Theme, Renderer> {
    if editing_world {
        if let Some(selected_map) = map_selection.selected_map {
            let world = world.borrow();
            let map = world.get_map(selected_map).unwrap();

            let properties = world
                .get_properties(None)
                .into_iter()
                .chain(map.get_properties(None))
                .collect();

            return property_editor::view(Some(properties), theme);
        }
        return Space::new().into();
    }

    let selected_layer_type = if let Some(selected_layer_id) = map_selection.selected_layer {
        let world = world.borrow();
        let layers = world.layer_definitions.borrow();
        Some(layers.get_layer_by_id(selected_layer_id).unwrap().layer_type.clone())
    } else {
        None
    };

    PaneGrid::new(sidebar_state, |_pane, state, _is_maximized| {
        match state {
            SidebarPane::Layers => {
                layer_selector::view(world.clone(), map_selection, 20.0, theme).into()
            }
            SidebarPane::Secondary if
                matches!(selected_layer_type, Some(LayerType::TileLayer(_)))
            => {
                column([
                    tileset_selector::view(world.clone(), tileset_selection).into(),

                    custom_container(
                        nav_area(TilesetCanvas::view(world.clone(), tileset_selection.clone())),
                    )
                        .style(inset_content_container)
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .clip(true)
                        .into(),
                ]).into()
            }
            SidebarPane::Secondary if
                matches!(selected_layer_type, Some(LayerType::ObjectLayer(_)))
            => {
                template_selector::view(world.clone(), obj_selection, 20.0).into()
            }
            SidebarPane::Secondary => { Space::new().into() }
        }
    })
        .min_size(globals::PIXEL_SIZE * 128.0)
        .spacing(globals::PIXEL_SIZE * 4.0)
        .on_resize(5.0, |event| Message::Pane(PaneEvent::ResizeSidebar(event)))
        .into()
}
