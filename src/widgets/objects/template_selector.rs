use std::{cell::RefCell, rc::Rc};

use iced::{
    Element, Length, Theme, widget::{container, row, text},
};

use crate::{Message, object_selection::ObjectSelection, tilemap::tilemap_world::TilemapWorld, updating::objects::ObjectEvent, widgets::primitives::list_select};

pub fn view<'a>(
    world: Rc<RefCell<TilemapWorld>>,
    obj_selection: &ObjectSelection,
    item_height: f32
) -> Element<'a, Message> {
    let world = world.borrow();
	let obj_templates = world.obj_templates.borrow();

    let mut items = Vec::with_capacity(obj_templates.len());

    let selected_obj = obj_selection.selected_template.as_ref();

    for template in obj_templates.get_objs() {
        let template_id = template.id;
        let name = &template.name;

        let selected = selected_obj.is_some_and(|id| *id == template_id);

        let item: Element<'a, Message> = container(
            row![
                text(name.clone())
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
            .into();

        items.push(item);
    }

    list_select::view(items, |index| Message::Object(ObjectEvent::SetActiveTemplateIndex(index)))
}
