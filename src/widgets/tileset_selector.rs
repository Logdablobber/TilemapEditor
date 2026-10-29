use std::{ cell::RefCell, rc::Rc };

use iced::{ Element, Length, widget::pick_list };

use crate::{
    Message,
    TilesetEvent,
    tilemap::tilemap_world::TilemapWorld,
    widgets::tileset_canvas::TilesetSelection,
};

pub fn view<'a>(
    world: Rc<RefCell<TilemapWorld>>,
    selection: &TilesetSelection
) -> Element<'a, Message> {
    let tilesets = &world.borrow().tilesets;

    let names = tilesets.get_tileset_names();

    pick_list(names, tilesets.get_tileset_name_by_id(selection.selected_tileset), |name|
        Message::Tileset(TilesetEvent::SetActiveTilesetName(name))
    )
        .placeholder("Select Tileset")
        .width(Length::Fill)
        .into()
}
