use std::{ cell::RefCell, rc::Rc };

use iced::{ Color, Element, Length, Renderer, widget::{ checkbox, column, container, row, text } };

use crate::{
    Message,
    TilemapEvent,
    theme::Theme,
    tilemap::tilemap_world::TilemapWorld,
    utils::globals,
    widgets::{
        primitives::{
            custom_container::{ custom_container, inset_container, inset_content_container },
            custom_scrollable::custom_scrollable,
            list_select,
        },
        tilemap_canvas::MapSelectionState,
    },
};

pub fn view<'a>(
    world: Rc<RefCell<TilemapWorld>>,
    map_selection: &MapSelectionState,
    item_height: f32,
    theme: &Theme
) -> Element<'a, Message, Theme, Renderer> {
    let world = world.borrow();

    let mut map = None;

    if let Some(selected_map) = map_selection.selected_map {
        map = world.get_map(selected_map);
    }

    let layers = world.layer_definitions.borrow();

    let mut items = Vec::with_capacity(layers.count());

    let selected_layer = map_selection.selected_layer.unwrap_or_default();

    for i in 0..layers.count() {
        let layer = &layers.get_layer(i);

        let layer_id = layer.id;
        let enabled = map.is_some_and(|map| map.get_layer(layer.id).unwrap().enabled);
        let name = layer.name.clone();

        let selected = layer_id == selected_layer;

        let item = container(
            row![
                checkbox::<Message, Theme, Renderer>(enabled).on_toggle(move |value|
                    Message::Tilemap(TilemapEvent::SetLayerEnabled(layer_id.clone(), value))
                ),
                text(name.to_string())
            ]
        )
            .style(move |theme: &Theme| {
                let background: iced::Color = if selected {
                    theme.background
                } else {
                    Color::TRANSPARENT
                };

                container::background(background)
            })
            .width(Length::Fill)
            .height(Length::Fixed(item_height))
            .into();

        items.push(item);
    }

    let padding = globals::PIXEL_SIZE * 3.0;

    custom_container(
        column([
            text("Layers").into(),
            custom_container(
                custom_scrollable(
                    list_select::view(items, |index|
                        Message::Tilemap(TilemapEvent::SetActiveLayerIndex(index))
                    ),
					theme
                ).y_step_size(item_height),
            )
				.style(inset_content_container)
                .height(Length::Fill)
                .clip(true)
				.padding(theme.inset_content_border.as_ref().unwrap().get_size()) // TODO: make this default to other things when ICB doesn't exist
                .into(),
        ]),
    )
        .style(inset_container)
        .padding(padding)
        .height(Length::Fill)
        .into()
}
