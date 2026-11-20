use std::{ collections::HashMap, sync::Arc };

use iced::{
    Length,
    Padding,
    Renderer,
    Task,
    alignment::Horizontal,
    widget::{ column, container, row, text },
};

use crate::{
    Message, theme::Theme, tile_selection::TileSelectionPoint, tilesets::tileset::TilesetData, updating::{ dialog::{ DialogEvent, DialogsEvent }, tileset::TilesetEvent }, utils::clipboard_funcs::MiniTilesetData, widgets::{ dialog_panel::Dialog, primitives::{custom_scrollable::{CustomScrollable, Direction, Scrollbar, custom_scrollable}, default_button::default_button} },
};

#[derive(Debug, Clone)]
pub enum TilesetBindingDialogEvent {
    Save,
    BindTileset(usize, TilesetData),
}

impl DialogEvent for TilesetBindingDialogEvent {}

pub struct TilesetBindingDialog {
    pub tilesets_to_bind: HashMap<MiniTilesetData, Vec<TileSelectionPoint>>,
    pub bound_tilesets: Vec<Option<TilesetData>>,
    pub existing_tilesets: Vec<TilesetData>,
}

impl Dialog for TilesetBindingDialog {
    fn title(&self) -> &'static str {
        "Missing Tilesets"
    }

    fn view<'a>(&'a self, theme: &Theme) -> iced::Element<'a, Message, Theme, Renderer> {
        let mut items = Vec::with_capacity(self.tilesets_to_bind.len());

        for (tileset, i) in self.tilesets_to_bind.keys().zip(0..self.tilesets_to_bind.len()) {
            items.push(
                row![
                    container(
                        text(format!("{} ({} tiles)", tileset.name, tileset.tile_count))
                    ).align_left(Length::FillPortion(1)),
                    container(
                        // TODO: Implement pick list
                        text("To Implement")
                        // pick_list(
                        //     self.existing_tilesets.clone(),
                        //     self.bound_tilesets[i].clone(),
                        //     move |item|
                        //         Message::Dialog(
                        //             DialogsEvent::UpdateDialog(
                        //                 Arc::new(TilesetBindingDialogEvent::BindTileset(i, item))
                        //             )
                        //         )
                        // )
                    ).align_right(Length::FillPortion(1))
                ].into()
            );
        }

        let confirm_message = if self.bound_tilesets.iter().all(|tileset| tileset.is_some()) {
            Some(
                Message::Dialog(
                    DialogsEvent::UpdateDialog(Arc::new(TilesetBindingDialogEvent::Save))
                )
            )
        } else {
            None
        };

        container(
            column([
                text("Manual Binding Required").into(),
                custom_scrollable(column(items), theme).into(),
                default_button("Confirm").on_press_maybe(confirm_message).into(),
            ])
                .align_x(Horizontal::Center)
                .padding(Padding::new(10.0))
        )
            .width(Length::Fixed(600.0))
            .height(Length::Fixed(400.0))
            .into()
    }

    fn update(&mut self, event: &dyn std::any::Any) -> iced::Task<Message> {
        let binding_event_maybe = event.downcast_ref::<TilesetBindingDialogEvent>();

        if let Some(binding_event) = binding_event_maybe {
            match binding_event {
                TilesetBindingDialogEvent::Save => {
                    let mut res: HashMap<TilesetData, Vec<TileSelectionPoint>> = HashMap::new();

                    for ((_tileset, tiles), bound_tileset_maybe) in self.tilesets_to_bind
                        .iter()
                        .zip(&self.bound_tilesets) {
                        if let Some(bound_tileset) = bound_tileset_maybe {
                            if let Some(existing_tiles) = res.get_mut(bound_tileset) {
                                existing_tiles.append(&mut tiles.clone());
                            } else {
                                res.insert(bound_tileset.clone(), tiles.clone());
                            }
                        }
                    }

                    return Task::done(
                        Message::Tileset(TilesetEvent::FinishLoadingTiles(res))
                    ).chain(Task::done(Message::Dialog(DialogsEvent::CloseDialogs)));
                }
                TilesetBindingDialogEvent::BindTileset(index, tileset) => {
                    self.bound_tilesets[*index] = Some(tileset.clone());
                }
            }
        }

        Task::none()
    }
}
