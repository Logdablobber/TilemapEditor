use iced::{ Element, theme, widget::{ column, mouse_area } };

pub fn view<'a, Message, Theme, Renderer>(
    elements: impl IntoIterator<Item = Element<'a, Message, Theme, Renderer>>,
    on_selected: impl Fn(usize) -> Message
)
    -> Element<'a, Message, Theme, Renderer>
    where Message: Clone + 'a, Theme: theme::Base + 'a, Renderer: iced::advanced::Renderer + 'a
{
    let mut i = 0;

    let items = elements.into_iter().map(|element| {
        let item = mouse_area(element).on_press(on_selected(i)).into();

        i += 1;

        item
    });

    column(items).clip(true).into()
}
