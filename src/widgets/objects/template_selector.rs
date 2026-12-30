use std::{ cell::RefCell, rc::Rc };

use iced::{ Element, Length, Renderer, widget::{ container, row, text } };

use crate::{
    Message,
    object_selection::ObjectSelection,
    theme::Theme,
    tilemap::tilemap_world::TilemapWorld,
    updating::objects::ObjectEvent,
    widgets::primitives::list_select,
};

pub fn view<'a>(
    world: Rc<RefCell<TilemapWorld>>,
    obj_selection: &ObjectSelection,
    item_height: f32
) -> Element<'a, Message, Theme, Renderer> {
    let world = world.borrow();
    let obj_templates = world.obj_templates.borrow();

    let mut items = Vec::with_capacity(obj_templates.len());

    let selected_obj = obj_selection.selected_template.as_ref();

    for template in obj_templates.get_objs() {
        let template_id = template.id;
        let name = &template.name;

        let selected = selected_obj.is_some_and(|id| *id == template_id);

        let item = container(row![text(name.to_string())])
            .style(move |theme: &Theme| {
                let background: iced::Color = if selected {
                    theme.dark_background
                } else {
                    theme.background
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
