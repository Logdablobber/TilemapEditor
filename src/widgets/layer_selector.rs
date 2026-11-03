use std::{ cell::RefCell, rc::Rc };

use iced::{
    Element,
    Length,
    Renderer,
    Theme,
    widget::{
        Scrollable,
        Space,
        checkbox,
        column,
        container,
        mouse_area,
        row,
        scrollable::{ Direction, Scrollbar },
        text,
    },
};

use crate::{
    Message,
    TilemapEvent,
    tilemap::{ tilemap_world::TilemapWorld },
    widgets::tilemap_canvas::MapSelectionState,
};

pub fn view<'a>(
    world: Rc<RefCell<TilemapWorld>>,
    map_selection: &MapSelectionState,
    item_height: f32
) -> Element<'a, Message> {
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

        let item: Element<'a, Message> = mouse_area(
            container(
                row![
                    checkbox::<Message, Theme, Renderer>(enabled).on_toggle(move |value|
                        Message::Tilemap(TilemapEvent::SetLayerEnabled(layer_id.clone(), value))
                    ),
                    text(name.unwrap_or_default())
                ]
            )
                .style(move |theme: &Theme| {
                    let background: iced::Color = if selected {
                        theme.extended_palette().background.weaker.color
                    } else {
                        theme.extended_palette().background.base.color
                    };

                    container::background(background)
                })
                .width(Length::Fill)
                .height(Length::Fixed(item_height))
        )
            .on_press(Message::Tilemap(TilemapEvent::SetActiveLayer(layer_id)))
            .into();
        // TODO: Fix this capturing events

        items.push(item);
    }

    Scrollable::new(column(items).clip(true))
        .direction(Direction::Vertical(Scrollbar::new()))
        .auto_scroll(true)
        .into()
}
