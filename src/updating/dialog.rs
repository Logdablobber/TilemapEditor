use iced::{Task, advanced::widget::operate, widget::Id};

use crate::{Editor, Message, load_tileset, log, tilemap::layer_definition::{LayerDefinition, LayerType}, tilesets::tileset::TilesetData, updating::{dialog::DialogEvent::{CloseDialogs, LayerDialog, OpenLayerDialog, OpenTilesetDialog, TilesetDialog}, state::StateEvent}, utils::id, widgets::{dialog_panel::DialogState, operations::list_operations, property_editor::property::{HasProperties as _, Property}}};

#[derive(Debug, Clone)]
pub enum DialogEvent {
	OpenTilesetDialog,
	OpenLayerDialog,
	CloseDialogs,

	TilesetDialog(TilesetDialogEvent),
	LayerDialog(LayerDialogEvent),
}

#[derive(Debug, Clone)]
pub enum TypedDialogEvent<T>
	where T: std::fmt::Debug + Clone {

	NewItem,
	AddItem(T),

	SelectItem(usize),

	Save,
	Saved(Vec<usize>),

	UpdateProperty(u32, Property)
}

pub type TilesetDialogEvent = TypedDialogEvent<TilesetData>;
pub type LayerDialogEvent = TypedDialogEvent<LayerDefinition>;

impl Editor {
	pub fn update_dialog(&mut self, event: DialogEvent) -> Task<Message> {
	
		match event {
			OpenTilesetDialog => {
				log!("Openning Tileset Dialog!");
				let world = self.world.borrow();

				let tilesets = world.tilesets.get_tileset_data();

				self.current_dialog = DialogState::TilesetDialog(0, tilesets);
			},
			OpenLayerDialog => {
				log!("Openning Layer Dialog!");
				let world = self.world.borrow();
				let layer_defs = world.layer_definitions.borrow();

				let layers = layer_defs.get_layers();

				self.current_dialog = DialogState::LayerDialog(0, layers.clone());
			}
			CloseDialogs => {
				self.current_dialog = DialogState::None;
			},

			TilesetDialog(event) => {
				return self.update_tileset_dialog(event);
			},

			LayerDialog(event) => {
				return self.update_layer_dialog(event);
			}
		}

		Task::none()
	}

	fn update_tileset_dialog(&mut self, event: TilesetDialogEvent) -> Task<Message> {

		if let DialogState::TilesetDialog(selected_index, tilesets) = &mut self.current_dialog {
			match event {
				TilesetDialogEvent::NewItem => {
					let tileset_data = load_tileset();

					if let Some(tileset) = tileset_data {
						return self.update(Message::Dialog(DialogEvent::TilesetDialog(TilesetDialogEvent::AddItem(tileset))));
					}
				}
				TilesetDialogEvent::AddItem(item) => {
					tilesets.push(item);

					return Task::map(operate(list_operations::add_list_item(Id::new("tilesets"))), |_| Message::None)
				}
				TilesetDialogEvent::SelectItem(index) => {
					*selected_index = index;
				},
				TilesetDialogEvent::Save => {
					log!("Updating Tilesets!");
					let operation = list_operations::get_list_order(Id::new("tilesets"));

					return Task::map(operate(operation), |order| Message::Dialog(DialogEvent::TilesetDialog(TilesetDialogEvent::Saved(order))));
				},
				TilesetDialogEvent::Saved(order) => {
					let inits;

					{
						let mut world = self.world.borrow_mut();

						let tileset_collection = &mut world.tilesets;

						inits = tileset_collection.set_tilesets(tilesets.clone());

						tileset_collection.reorder_tilesets(order);
					}

					return inits.chain(self.update(Message::Dialog(DialogEvent::CloseDialogs))).chain(self.update(Message::State(StateEvent::SaveState)));
				},
				TilesetDialogEvent::UpdateProperty(id, property) => {
					for tileset in tilesets {
						if tileset.id == id {
							tileset.update_property(property);
							break;
						}
					}
				}
			}
		}

		Task::none()
	}

	fn update_layer_dialog(&mut self, event: LayerDialogEvent) -> Task<Message> {
		if let DialogState::LayerDialog(selected_index, layers) = &mut self.current_dialog {
			match event {
				LayerDialogEvent::NewItem => {
					let new_item = LayerDefinition {
											name: "test".to_string(),
											id: id::bump_id(),
											layer_type: LayerType::TileLayer
										};

					return self.update(Message::Dialog(DialogEvent::LayerDialog(LayerDialogEvent::AddItem(new_item))))
				}
				LayerDialogEvent::AddItem(item) => {
					layers.push(item);

					return Task::map(operate(list_operations::add_list_item(Id::new("layers"))), |_| Message::None)
				},
				LayerDialogEvent::SelectItem(index) => {
					*selected_index = index;
				}
				LayerDialogEvent::Save => {
					log!("Updating Layers!");

					let operation = list_operations::get_list_order(Id::new("layers"));

					return Task::map(operate(operation), |order| Message::Dialog(DialogEvent::LayerDialog(LayerDialogEvent::Saved(order))));
				},
				LayerDialogEvent::Saved(order) => {
					{
						let mut world = self.world.borrow_mut();
						{
							let mut layer_defs = world.layer_definitions.borrow_mut();

							layer_defs.set_layers(layers.clone());

							layer_defs.reorder_layers(order);
						}
						world.update_layers();
					}

					return self.update(Message::Dialog(DialogEvent::CloseDialogs)).chain(self.update(Message::State(StateEvent::SaveState)));
				},
				LayerDialogEvent::UpdateProperty(id, property) => {
					for layer in layers {
						if layer.id == id {
							layer.update_property(property);
							break;
						}
					}
				}
			}
		}

		Task::none()
	}
}