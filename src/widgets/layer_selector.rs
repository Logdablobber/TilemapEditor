use std::{ cell::RefCell, rc::Rc };

use iced::{ Element, Length, Renderer, widget::{ Space, column, container, row, text } };

use crate::{
    Message,
    TilemapEvent,
    theme::Theme,
    tilemap::tilemap_world::TilemapWorld,
    utils::globals,
    widgets::{
        primitives::{ custom_container::{ inset_container, inset_content_container }, list_select },
        tilemap_canvas::MapSelectionState,
    },
};

pub fn view<'a>(
    world: Rc<RefCell<TilemapWorld>>,
    map_selection: &MapSelectionState,
    item_height: f32
) -> Element<'a, Message, Theme, Renderer> {
    let world = world.borrow();

    if map_selection.selected_map.is_none() {
        return Space::new().into();
    }

    let map = world.get_map(map_selection.selected_map.unwrap());

    if map.is_none() {
        return Space::new().into();
    }

    let map = map.unwrap();

    let mut items = Vec::with_capacity(map.layers.len());

    let selected_layer = map_selection.selected_layer.unwrap_or_default();

    for i in 0..map.layers.len() {
        let layer = &map.layers[i];

        let layer_id = layer.id;
        let enabled = layer.enabled;
        let name = layer.get_name();

        let selected = layer_id == selected_layer;

        let item = container(
            row![
                // TODO: Implement checkbox
                // checkbox::<Message, Theme, Renderer>(enabled).on_toggle(move |value|
                //     Message::Tilemap(TilemapEvent::SetLayerEnabled(layer_id.clone(), value))
                // ),
                text(name.unwrap_or_default())
            ]
        )
            .style(move |theme: &Theme| {
                let background: iced::Color = if selected {
                    theme.background
                } else {
                    theme.dark_background
                };

                container::background(background)
            })
            .width(Length::Fill)
            .height(Length::Fixed(item_height))
            .into();

        items.push(item);
    }

    inset_container(
        column([
            text("Layers").into(),
            inset_content_container(
                // TODO: Implement scrollbar
                list_select::view(items, |index|
                    Message::Tilemap(TilemapEvent::SetActiveLayerIndex(index))
                )
            )
                .height(item_height * 8.0)
                .clip(true)
                .into(),
        ])
    )
        .padding(globals::PIXEL_SIZE * 5.0)
        .height(Length::Shrink)
        .into()
}
