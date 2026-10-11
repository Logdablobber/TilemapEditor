use std::{cell::RefCell, cmp::{max, min}, rc::Rc};

use iced::{Length, Point, Rectangle, Size, Theme, Vector, advanced::{Renderer as _, Widget, graphics::geometry::{Renderer as _, frame::Backend as _}, image::Handle, layout, widget}, mouse, widget::{canvas::{self, Path, Stroke}, image::FilterMethod}};

use crate::{Message, TilemapEvent, tile_selection::TileSelection, tilemap::{tilemap_layer::TilemapLayer, tilemap_world::TilemapWorld}, tilesets::tileset_collection::TilesetCollection, updating::{state::StateEvent, tilemap::TilemapEvent::MoveSelection, tileset::TilesetEvent}, utils::{funcs::as_point, globals, point_extensions::distance_squared}} ;

#[derive(Debug)]
pub struct TilemapCanvas {
	world: Rc<RefCell<TilemapWorld>>,
	tile_selection: TileSelection,
	map_selection: MapSelectionState,
	editing_world: bool,
}

impl<'a> Widget<Message, Theme, iced::Renderer> for TilemapCanvas {
	fn size(&self) -> Size<Length> {
		return Size::new(Length::Fill, Length::Fill)
	}

	fn tag(&self) -> iced::advanced::widget::tree::Tag {
		struct Marker;
		return widget::tree::Tag::of::<Marker>();
	}

	fn state(&self) -> widget::tree::State {
		widget::tree::State::new(TilemapState::default())
	}

	fn layout(
		&mut self,
		_tree: &mut iced::advanced::widget::Tree,
		_renderer: &iced::Renderer,
		_limits: &iced::advanced::layout::Limits,
	) -> iced::advanced::layout::Node {
		
		let world = self.world.borrow();

		return layout::Node::new(world.get_size());
	}

	fn mouse_interaction(
		&self,
		_tree: &widget::Tree,
		_layout: layout::Layout<'_>,
		cursor: mouse::Cursor,
		_viewport: &Rectangle,
		_renderer: &iced::Renderer,
	) -> mouse::Interaction
	{
		let cursor_pos = cursor.position();
		if cursor_pos.is_none() {
			return iced::advanced::mouse::Interaction::None;
		}
		let cursor_pos = cursor_pos.unwrap();

		match self.is_over_selected(cursor_pos) {			
			ResizeDrag::TopLeft => mouse::Interaction::ResizingDiagonallyDown,
			ResizeDrag::Top => mouse::Interaction::ResizingVertically,
			ResizeDrag::TopRight => mouse::Interaction::ResizingDiagonallyUp,
			
			ResizeDrag::Left => mouse::Interaction::ResizingHorizontally,
			ResizeDrag::Center if self.editing_world => mouse::Interaction::AllScroll,
			ResizeDrag::Right => mouse::Interaction::ResizingHorizontally,

			ResizeDrag::BottomLeft => mouse::Interaction::ResizingDiagonallyUp,
			ResizeDrag::Bottom => mouse::Interaction::ResizingVertically,
			ResizeDrag::BottomRight => mouse::Interaction::ResizingDiagonallyDown,

			_ => mouse::Interaction::None
		}
	}

	fn draw(
		&self,
		tree: &iced::advanced::widget::Tree,
		renderer: &mut iced::Renderer,
		theme: &Theme,
		_style: &iced::advanced::renderer::Style,
		layout: iced::advanced::Layout<'_>,
		_cursor: iced::advanced::mouse::Cursor,
		viewport: &Rectangle,
	) {
		let state = tree.state.downcast_ref::<TilemapState>();
		let bounds = layout.bounds();

		let viewport = *viewport - Vector::new(bounds.x, bounds.y);

		let world = self.world.borrow();

		renderer.with_translation(Vector::new(bounds.x, bounds.y), |renderer| {

			let tile_width = world.tile_width as f32;
			let tile_height = world.tile_height as f32;

			renderer.with_layer(viewport, |renderer| {
				for map in &world.tilemaps {

					let map_pos = Vector::new(map.x as f32, map.y as f32);
					let map_size = Size::new(map.width as f32 * tile_width, map.height as f32 * tile_height);

					if map_pos.x > bounds.x + bounds.width || map_pos.y > bounds.y + bounds.height ||
						map_pos.x + map_size.width < bounds.x ||
						map_pos.y + map_size.height < bounds.y {
						continue;
					}

					renderer.with_translation(map_pos, |renderer| {

						let selected;
						
						if let Some(selected_map) = self.map_selection.selected_map && selected_map == map.id {
							selected = true
						} else { selected = false; }

						let mut frame = canvas::Frame::new(renderer, bounds.size());

						// draw layer backdrop
						frame.fill_rectangle(Point::ORIGIN, map_size, theme.extended_palette().background.weaker.color);

						for x in 0..=map.width {
							let x1 = x as f32 * tile_width;

							let line = Path::line(Point::new(x1, 0.0), 
														Point::new(x1, map_size.height));

							frame.stroke(&line, Stroke::default().with_color(theme.extended_palette().background.weak.color).with_width(0.75));
						}

						for y in 0..=map.height {
							let y1 = y as f32 * tile_height;

							let line = Path::line(Point::new(0.0, y1), 
														Point::new(map_size.width, y1));

							frame.stroke(&line, Stroke::default().with_color(theme.extended_palette().background.weak.color).with_width(0.75));
						}

						renderer.draw_geometry(frame.into_geometry());

						for layer in &map.layers {

							renderer.with_layer(viewport - map_pos, |renderer| {

								let mut frame = canvas::Frame::new(renderer, bounds.size());

								self.draw_layer(state,
												&self.world.borrow().tilesets, 
												layer, 
												map.width, 
												map.height, 
												tile_width, 
												tile_height, 
												selected,
												&mut frame,
												&(viewport - map_pos));

								renderer.draw_geometry(frame.into_geometry());
							});
						}

						let selection_color = theme.palette().primary;

						if !self.editing_world {

							// temp selection rect
							if self.tile_selection.selection_enabled &&
								!state.dragging_selection &&
								let Some(pressed_x) = state.pressed_tile_x &&
								let Some(pressed_y) = state.pressed_tile_y &&
								let Some(mouse_x) = state.mouse_tile_x &&
								let Some(mouse_y) = state.mouse_tile_y &&
								(mouse_x != pressed_x || mouse_y != pressed_y) {

								renderer.with_layer(viewport - map_pos, |renderer| {

									let mut frame = canvas::Frame::new(renderer, bounds.size());

									let start_x = max(min(pressed_x, mouse_x), 0);
									let start_y = max(min(pressed_y, mouse_y), 0);
									let size_x = min(mouse_x.abs_diff(pressed_x) + 1, map.width - start_x);
									let size_y = min(mouse_y.abs_diff(pressed_y) + 1, map.height - start_y);

									frame.stroke_rectangle(Point::new((start_x * world.tile_width) as f32, (start_y * world.tile_height) as f32), 
															Size::new((size_x * world.tile_width) as f32, (size_y * world.tile_height) as f32), 
															Stroke::default().with_color(selection_color).with_width(0.75));

									renderer.draw_geometry(frame.into_geometry());
								});
							}

							// temp selection rect
							if 	let Some(start_x) = self.tile_selection.selection_start_x &&
								let Some(start_y) = self.tile_selection.selection_start_y &&
								let Some(width) = self.tile_selection.selection_width &&
								let Some(height) = self.tile_selection.selection_height
							{

								renderer.with_layer(viewport - map_pos, |renderer| {

									let mut frame = canvas::Frame::new(renderer, bounds.size());

									frame.stroke_rectangle(Point::new((start_x * world.tile_width) as f32, (start_y * world.tile_height) as f32), 
															Size::new((width * world.tile_width) as f32, (height * world.tile_height) as f32), 
															Stroke::default().with_color(selection_color).with_width(1.5));

									renderer.draw_geometry(frame.into_geometry());
								});
							}
						}

						if selected {

							renderer.with_layer(viewport - map_pos, |renderer| {

								let mut frame = renderer.new_frame(viewport - map_pos);

								// draw border 
								let border_stroke = Stroke::default().with_color(selection_color).with_width(3.0);

								let border_rect = Path::rectangle(Point::ORIGIN, Size::new(map_size.width, map_size.height));

								frame.stroke(&border_rect, border_stroke);

								const OFFSET: f32 = globals::RESIZE_NODE_RADIUS + globals::RESIZE_NODE_OFFSET;

								let top_left_drag = Path::circle(Point::new(-OFFSET, -OFFSET), globals::RESIZE_NODE_RADIUS);
								let top_drag = Path::circle(Point::new(map_size.width * 0.5, -OFFSET), globals::RESIZE_NODE_RADIUS);
								let top_right_drag = Path::circle(Point::new(map_size.width + OFFSET, -OFFSET), globals::RESIZE_NODE_RADIUS);

								let left_drag = Path::circle(Point::new(-OFFSET, map_size.height * 0.5), -globals::RESIZE_NODE_RADIUS);
								let right_drag = Path::circle(Point::new(map_size.width + OFFSET, map_size.height * 0.5), -globals::RESIZE_NODE_RADIUS);

								let bottom_left_drag = Path::circle(Point::new(-OFFSET, map_size.height + OFFSET), globals::RESIZE_NODE_RADIUS);
								let bottom_drag = Path::circle(Point::new(map_size.width * 0.5, map_size.height + OFFSET), globals::RESIZE_NODE_RADIUS);
								let bottom_right_drag = Path::circle(Point::new(map_size.width + OFFSET, map_size.height + OFFSET), globals::RESIZE_NODE_RADIUS);

								frame.fill(&top_left_drag, selection_color);
								frame.fill(&top_drag, selection_color);
								frame.fill(&top_right_drag, selection_color);

								frame.fill(&left_drag, selection_color);
								frame.fill(&right_drag, selection_color);

								frame.fill(&bottom_left_drag, selection_color);
								frame.fill(&bottom_drag, selection_color);
								frame.fill(&bottom_right_drag, selection_color);

								renderer.draw_geometry(frame.into_geometry());
							});
						}
					});
				}
			});
		});
	}

	fn update(
		&mut self,
		tree: &mut widget::Tree,
		event: &iced::Event,
		_layout: layout::Layout<'_>,
		_cursor: iced::advanced::mouse::Cursor,
		_renderer: &iced::Renderer,
		_clipboard: &mut dyn iced::advanced::Clipboard,
		shell: &mut iced::advanced::Shell<'_, Message>,
		_viewport: &Rectangle,
	)
	{
		let state = tree.state.downcast_mut::<TilemapState>();

		match event {
			iced::Event::Mouse(mouse_event) => {
				match mouse_event {
					iced::mouse::Event::ButtonPressed(button) => {
						match button {
							iced::mouse::Button::Left => {
								state.left_down = true;

								if let Some(mouse_x) = state.mouse_tile_x &&
									let Some(mouse_y) = state.mouse_tile_y {

									state.pressed_tile_x = state.mouse_tile_x;
									state.pressed_tile_y = state.mouse_tile_y;

									if self.tile_selection.selection_enabled &&
										!state.dragging_selection &&
										self.tile_selection.selection_start_x.is_some() &&
										Self::is_in_selection(mouse_x, mouse_y, &self.tile_selection) {
										
										state.dragging_selection = true;
										shell.publish(Message::Tilemap(TilemapEvent::PickupSelection));
										return;
									}

									if !state.right_down && !self.tile_selection.selection_enabled {
	
										shell.publish(Message::Tilemap(TilemapEvent::SetTile(mouse_x, mouse_y)));
									}
								}
								return;
							},
							iced::mouse::Button::Right => {
								state.right_down = true;
								if let Some(mouse_x) = state.mouse_tile_x &&
									let Some(mouse_y) = state.mouse_tile_y && 
									!state.dragging_selection {

									shell.publish(Message::Tilemap(TilemapEvent::EraseTile(mouse_x, mouse_y)));
								}

								state.pressed_tile_x = None;
								state.pressed_tile_y = None;
								shell.request_redraw();
								return;
							},
							_ => {}
						}
					},
					iced::mouse::Event::ButtonReleased(button) => {
						match button {
							iced::mouse::Button::Left => {
								state.left_down = false;

								if self.tile_selection.selection_enabled &&
									let Some(mouse_x) = state.mouse_tile_x &&
									let Some(mouse_y) = state.mouse_tile_y
								{
									// drop selection
									if state.dragging_selection {
										shell.publish(Message::Tilemap(TilemapEvent::SetTile(self.tile_selection.selection_start_x.unwrap(), self.tile_selection.selection_start_y.unwrap())));
										shell.publish(Message::Tileset(TilesetEvent::ResetTileSelection));
										state.dragging_selection = false;

										shell.publish(Message::State(StateEvent::SaveState));
									}
									// discard selection
									else if let Some(pressed_x) = state.pressed_tile_x &&
											let Some(pressed_y) = state.pressed_tile_y {
										if mouse_x == pressed_x && mouse_y == pressed_y {
											shell.publish(Message::Tilemap(TilemapEvent::ResetDragSelection));
										} 
										// create selection
										else if let Some(selected_map_id) = self.map_selection.selected_map &&
												let Some(selected_map) = self.world.borrow().get_map(selected_map_id) {

											let start_x = max(min(pressed_x, mouse_x), 0);
											let start_y = max(min(mouse_y, pressed_y), 0);
											let width = min(mouse_x.abs_diff(pressed_x) + 1, selected_map.width - start_x);
											let height = min(mouse_y.abs_diff(pressed_y) + 1, selected_map.height - start_y);

											shell.publish(Message::Tilemap(TilemapEvent::SetDragSelection(start_x, start_y, width, height)));
										}
									}
								}
								else if state.mouse_tile_x.is_some() {
								
									// save the state when the player stops drawing
									shell.publish(Message::State(StateEvent::SaveState));
								}

								state.pressed_tile_x = None;
								state.pressed_tile_y = None;
								shell.request_redraw();
								return;
							},
							iced::mouse::Button::Right => {
								state.right_down = false;

								if !self.tile_selection.selection_enabled &&
									state.mouse_tile_x.is_some() {

									// save the state when the player stops drawing
									shell.publish(Message::State(StateEvent::SaveState));
								}
								return;
							},
							_ => {}
						}
					}
					iced::mouse::Event::CursorMoved { position } => {
						if let Some(selected_map) = self.map_selection.selected_map {
							let world = self.world.borrow();

							let map = world.get_map(selected_map);

							if map.is_none() {
								return;
							}

							let map = map.unwrap();

							let position = *position - Vector::new(map.x as f32, map.y as f32);

							if position.x < 0.0 || position.y < 0.0 {
								state.mouse_tile_x = None;
								state.mouse_tile_y = None;
								shell.request_redraw();
								return;
							}

							let position = Vector::new(position.x as usize / world.tile_width, position.y as usize / world.tile_width);

							if position.x >= map.width ||
								position.y >= map.height {
								state.mouse_tile_x = None;
								state.mouse_tile_y = None;	
								shell.request_redraw();
								return;
							}

							if let Some(previous_x) = state.mouse_tile_x &&
								let Some(previous_y) = state.mouse_tile_y &&
								position.x == previous_x &&
								position.y == previous_y {
								return;
							}

							if self.tile_selection.random_enabled && !self.tile_selection.selection_enabled {
								shell.publish(Message::Tileset(TilesetEvent::RandomizeSelection));
							}

							if state.dragging_selection &&
								state.left_down &&
								let Some(previous_mouse_x) = state.mouse_tile_x &&
								let Some(previous_mouse_y) = state.mouse_tile_y && 
								Self::is_in_selection(previous_mouse_x, previous_mouse_y, &self.tile_selection) {

								let dx = (position.x as i32) - (previous_mouse_x as i32);
								let dy = (position.y as i32) - (previous_mouse_y as i32);

								shell.publish(Message::Tilemap(MoveSelection(dx, dy)));
							}	

							state.mouse_tile_x = Some(position.x);
							state.mouse_tile_y = Some(position.y);

							if !self.tile_selection.selection_enabled {
								if state.left_down {
									shell.publish(Message::Tilemap(TilemapEvent::SetTile(position.x, position.y)));
									return;
								}

								if state.right_down {
									shell.publish(Message::Tilemap(TilemapEvent::EraseTile(position.x, position.y)));
									return;
								}
							}

							shell.request_redraw();
							return;
						}
					},
					mouse::Event::CursorLeft => {
					
						state.mouse_tile_x = None;
						state.mouse_tile_y = None;
						shell.request_redraw();
					},
					_ => {}
				}
			},
			_ => {}
		}
	}
}

impl<'a> TilemapCanvas {
	pub fn view(world: Rc<RefCell<TilemapWorld>>, 
				selection: TileSelection, 
				map_selection: MapSelectionState,
				editing_world: bool) -> TilemapCanvas {

		TilemapCanvas { 
			world: world, 
			tile_selection: selection,
			map_selection: map_selection,
			editing_world: editing_world }
	}

	fn draw_layer(&self,
					state: &TilemapState,
					tilesets: &TilesetCollection,
					layer: &TilemapLayer,
					width: usize,
					height: usize,
					tile_width: f32,
					tile_height: f32,
					selected_map: bool,
					frame: &mut canvas::Frame,
					viewport: &Rectangle) {

		match layer {
			TilemapLayer::TileLayer(tile_layer) => {

				let selected_layer = selected_map && self.map_selection.selected_layer.unwrap_or_default() == tile_layer.id;

				let tile_size = Size::new(tile_width, tile_height);

				for y in 0..height {
					for x in 0..width {

						let tile_rect = Rectangle::new(Point::new(x as f32 * tile_size.width, y as f32 * tile_size.height),
																	tile_size);

						if !viewport.intersects(&tile_rect) {
							continue;
						}
						
						// draw low-res tiles
						if self.editing_world {
							let tile_id = tile_layer.data[y * width + x];
							if tile_id == 0 {
								continue;
							}

							let color_result = tilesets.get_tile_average(tile_id);

							if let Ok(possible_color) = color_result &&
								let Some(color) = possible_color {

								frame.fill_rectangle(tile_rect.position(), tile_rect.size(), color);
							}

							continue;
						}

						let mut tile_id = None;

						if selected_layer
						{
							if self.tile_selection.selection_enabled {
								if let Some(start_x) = self.tile_selection.selection_start_x &&
									x >= start_x &&
									let Some(start_y) = self.tile_selection.selection_start_y &&
									y >= start_y &&
									let Some(width) = self.tile_selection.selection_width &&
									x < start_x + width &&
									let Some(height) = self.tile_selection.selection_height &&
									y < start_y + height {

									let x1 = x - start_x;
									let y1 = y - start_y;

									for tile in &self.tile_selection.selected_tiles {
										if x1 == tile.x && y1 == tile.y {
											tile_id = Some(tile.tile_id);
											break;
										}
									}
								}
							}
							else if !state.right_down &&
									let Some(mouse_x) = state.mouse_tile_x &&
									let Some(mouse_y) = state.mouse_tile_y &&
									x >= mouse_x && y >= mouse_y &&
									Self::is_in_selection(x, y, &self.tile_selection){

								if self.tile_selection.random_enabled {
									if x == mouse_x && y == mouse_y && self.tile_selection.selected_tiles.len() != 0 {
										tile_id = Some(self.tile_selection.selected_tiles[self.tile_selection.random_index].tile_id);
									}
								}
								else {
									let x1 = x - mouse_x;
									let y1 = y - mouse_y;

									for tile in &self.tile_selection.selected_tiles {
										if x1 == tile.x && y1 == tile.y {
											tile_id = Some(tile.tile_id);
											break;
										}
									}
								}
							}
						} 
						
						if tile_id == None {
							tile_id = Some(tile_layer.data[y * width + x]);
						}

						let tile = tilesets.get_tile(tile_id.unwrap()).unwrap();

						let tile_image = canvas::Image::new(Handle::from_rgba(tile.width(), tile.height(), tile.take()))
														.filter_method(FilterMethod::Nearest);

						frame.draw_image(tile_rect, tile_image);

					}
				}
			}
			_ => {}
		}
		
	}

	pub fn is_in_selection(x: usize, y: usize, selection: &TileSelection) -> bool {
	
		if let Some(start_x) = selection.selection_start_x &&
			let Some(start_y) = selection.selection_start_y &&
			let Some(width) = selection.selection_width &&
			let Some(height) = selection.selection_height {
			
			return x >= start_x && y >= start_y && x < start_x + width && y < start_y + height;	
		}

		return true;
	}

	fn is_over_selected(&self, cursor_pos: Point) -> ResizeDrag {
		let world = self.world.borrow();

		let tile_width = world.tile_width as f32;
		let tile_height = world.tile_height as f32;

		if let Some(selected_map_id) = self.map_selection.selected_map &&
			let Some(map) = world.get_map(selected_map_id) {

			let map_x = map.x as f32 * tile_width;
			let map_y = map.y as f32 * tile_height;
			let map_width = map.width as f32 * tile_width;
			let map_height = map.height as f32 * tile_height;

			const RESIZE_OFFSET: f32 = globals::RESIZE_NODE_OFFSET + globals::RESIZE_NODE_RADIUS;
			const RESIZE_RADIUS_SQUARED: f32 = globals::RESIZE_NODE_RADIUS * globals::RESIZE_NODE_RADIUS;

			// Top
			if Point::new(map_x - RESIZE_OFFSET, map_y - RESIZE_OFFSET).distance_squared(&cursor_pos) <= RESIZE_RADIUS_SQUARED {
				return ResizeDrag::TopLeft
			}

			if Point::new(map_x + map_width * 0.5, map_y - RESIZE_OFFSET).distance_squared(&cursor_pos) <= RESIZE_RADIUS_SQUARED {
				return ResizeDrag::Top
			}

			if Point::new(map_x + map_width + RESIZE_OFFSET, map_y - RESIZE_OFFSET).distance_squared(&cursor_pos) <= RESIZE_RADIUS_SQUARED {
				return ResizeDrag::TopRight
			}

			// Middle
			if Point::new(map_x - RESIZE_OFFSET, map_y + map_height * 0.5).distance_squared(&cursor_pos) <= RESIZE_RADIUS_SQUARED {
				return ResizeDrag::Left
			}

			if Point::new(map_x + map_width + RESIZE_OFFSET, map_y + map_height * 0.5).distance_squared(&cursor_pos) <= RESIZE_RADIUS_SQUARED {
				return ResizeDrag::Right
			}

			// Bottom
			if Point::new(map_x - RESIZE_OFFSET, map_y + map_height + RESIZE_OFFSET).distance_squared(&cursor_pos) <= RESIZE_RADIUS_SQUARED {
				return ResizeDrag::BottomLeft
			}

			if Point::new(map_x + map_width * 0.5, map_y + map_height + RESIZE_OFFSET).distance_squared(&cursor_pos) <= RESIZE_RADIUS_SQUARED {
				return ResizeDrag::Bottom
			}

			if Point::new(map_x + map_width + RESIZE_OFFSET, map_y + map_height + RESIZE_OFFSET).distance_squared(&cursor_pos) <= RESIZE_RADIUS_SQUARED {
				return ResizeDrag::BottomRight
			}

			// Center
			if cursor_pos.x >= map_x &&
				cursor_pos.x < map_x + map_width &&
				cursor_pos.y >= map_y &&
				cursor_pos.y < map_y + map_height {

				return ResizeDrag::Center;	
			}
		}

		ResizeDrag::None
	}
}

enum ResizeDrag {
	None,

	TopLeft,
	Top,
	TopRight,

	Left,
	Center,
	Right,

	BottomLeft,
	Bottom,
	BottomRight,
}

#[derive(Default)]
pub struct TilemapState {
	pub left_down: bool,
	pub right_down: bool,
	pub mouse_tile_x: Option<usize>,
	pub mouse_tile_y: Option<usize>,
	pub pressed_tile_x: Option<usize>,
	pub pressed_tile_y: Option<usize>,
	pub dragging_selection: bool,
}

#[derive(Debug, Clone)]
pub struct MapSelectionState {
	
	pub selected_map: Option<u32>,
	pub selected_layer: Option<u32>,
}

impl Default for MapSelectionState {
	fn default() -> Self {
		Self {
			selected_map: Some(0),
			selected_layer: Some(0)
		}
	}
}