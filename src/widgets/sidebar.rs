use std::{ cell::RefCell, rc::Rc };

use iced::{
    Element,
    Length,
    Padding,
    Renderer,
    Theme,
    advanced::Widget,
    widget::{ Space, column, container, row, svg },
};

use crate::{
    ASSETS,
    Message,
    tilemap::tilemap_world::TilemapWorld,
    updating::{ dialog::DialogsEvent::{ OpenLayerDialog, OpenTilesetDialog }, world::WorldEvent },
    widgets::{
        layer_selector,
        primatives::{ button::button, nav_area::nav_area, panel::panel },
        property_editor::{ property::HasProperties, property_editor },
        tilemap_canvas::MapSelectionState,
        tileset_canvas::{ TilesetCanvas, TilesetSelection },
        tileset_selector,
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

            row![
                button(svg(ASSETS.svgs["apps"].clone()).width(Length::Fixed(30.0)))
                    .on_press(Message::Dialog(OpenTilesetDialog))
                    .width(Length::Shrink),

                Space::new().width(5.0),

                button(svg(ASSETS.svgs["layers"].clone()).width(Length::Fixed(30.0)))
                    .on_press(Message::Dialog(OpenLayerDialog))
                    .width(Length::Shrink),

                Space::new().width(5.0),

                button(svg(ASSETS.svgs["add"].clone()).width(Length::Fixed(30.0)))
                    .on_press(Message::World(WorldEvent::AddTilemap))
                    .width(Length::Shrink)
            ],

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
