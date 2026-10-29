use std::{ cell::RefCell, rc::Rc };

use iced::{
    Element,
    Length,
    Padding,
    Renderer,
    Theme,
    advanced::Widget,
    widget::{ Space, column, container, svg },
};

use crate::{
    ASSETS, Message, tilemap::tilemap_world::TilemapWorld, updating::{ dialog::DialogsEvent::{ OpenLayerDialog, OpenTilesetDialog }, world::WorldEvent }, widgets::{
        layer_selector, primatives::{ button::{button, button_group}, nav_area::nav_area, panel::panel }, property_editor::{ property::HasProperties, property_editor }, tilemap_canvas::MapSelectionState, tileset_canvas::{ TilesetCanvas, TilesetSelection }, tileset_selector,
    },
};

pub fn view<'a>(
    editing_world: bool,
    world: Rc<RefCell<TilemapWorld>>,
    map_selection: &MapSelectionState,
    tileset_selection: &TilesetSelection,
    width: f32,
    padding: f32
) -> Element<'a, Message> {
    panel(
        column![
            Space::new().height(10.0),

            button_group(vec![
                button(svg(ASSETS.svgs["menu-burger"].clone()).width(Length::Fill),
                        |theme| theme.palette().primary,
                        false),

                button(svg(ASSETS.svgs["apps"].clone()).width(Length::Fill),
                        |theme| theme.palette().warning,
                        false)
                    .on_press(Message::Dialog(OpenTilesetDialog)),

                button(svg(ASSETS.svgs["layers"].clone()).width(Length::Fill),
                        |theme| theme.palette().warning,
                        false)
                    .on_press(Message::Dialog(OpenLayerDialog)),

                button(svg(ASSETS.svgs["add"].clone()).width(Length::Fill),
                        |theme| theme.palette().success,
                        false)
                    .on_press(Message::World(WorldEvent::AddTilemap))
            ], true, Length::Fixed(30.0)),

            Space::new().height(10.0),

            get_sidebar_content(editing_world, world, map_selection, tileset_selection)
        ].into(),
        Padding::new(10.0),
        width,
        padding,
        padding,
        Length::Fill
    )
}

fn get_sidebar_content<'a>(
    editing_world: bool,
    world: Rc<RefCell<TilemapWorld>>,
    map_selection: &MapSelectionState,
    tileset_selection: &TilesetSelection
) -> Element<'a, Message> {
    if editing_world {
        if let Some(selected_map) = map_selection.selected_map {
            let world = world.borrow();
            let map = world.get_map(selected_map).unwrap();

            return property_editor::view(Some(map.get_properties()));
        }
        return Space::new().into();
    }

    column![
        layer_selector::view(world.clone(), map_selection, 20.0),

        Space::new().height(10.0),

        tileset_selector::view(world.clone(), tileset_selection),

        Space::new().height(10.0),

        container(
            nav_area(
                Box::new(TilesetCanvas::view(world.clone(), tileset_selection.clone())) as Box<
                    dyn Widget<Message, Theme, Renderer>
                >
            )
            //.max_offset(Vector::ZERO)
        )
            .width(Length::Fill)
            .height(Length::Fill)
            .clip(true)
    ].into()
}
