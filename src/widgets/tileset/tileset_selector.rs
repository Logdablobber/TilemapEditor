use std::{ cell::RefCell, rc::Rc };

use iced::{ Element, Renderer, widget::{text, pick_list} };

use crate::{
    Message,
    theme::Theme,
    tilemap::tilemap_world::TilemapWorld,
    widgets::tileset::tileset_canvas::TilesetSelection,
};

pub fn view<'a>(
    world: Rc<RefCell<TilemapWorld>>,
    selection: &TilesetSelection
) -> Element<'a, Message, Theme, Renderer> {
    let tilesets = &world.borrow().tilesets;

    let names = tilesets.get_tileset_names();

    // TODO: Implement pick list

    // pick_list(names, tilesets.get_tileset_name_by_id(selection.selected_tileset), |name|
    //     Message::Tileset(TilesetEvent::SetActiveTilesetName(name))
    // )
    //     .placeholder("Select Tileset")
    //     .width(Length::Fill)
    //     .into()

    text("To implement").into()
}
