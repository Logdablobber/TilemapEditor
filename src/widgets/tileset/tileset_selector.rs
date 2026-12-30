use std::{ cell::RefCell, rc::Rc };

use iced::{ Element, Length, Renderer };

use crate::{
    Message, theme::Theme, tilemap::tilemap_world::TilemapWorld, updating::tileset::TilesetEvent, widgets::{
        primitives::custom_pick_list::custom_pick_list,
        tileset::tileset_canvas::TilesetSelection,
    },
};

pub fn view<'a>(
    world: Rc<RefCell<TilemapWorld>>,
    selection: &TilesetSelection
) -> Element<'a, Message, Theme, Renderer> {
    let tilesets = &world.borrow().tilesets;

    let names = tilesets.get_tileset_names();

    custom_pick_list(names, tilesets.get_tileset_name_by_id(selection.selected_tileset), |name|
        Message::Tileset(TilesetEvent::SetActiveTilesetName(name.into_boxed_str()))
    )
        .placeholder("Select Tileset")
        .width(Length::Fill)
        .into()
}
