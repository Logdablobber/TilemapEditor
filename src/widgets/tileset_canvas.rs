use std::{cell::RefCell, ops::{BitAndAssign, BitOr, Not}, rc::Rc};


use bitvec::{bitvec, order::Lsb0, vec::BitVec};
use iced::{Event, Length, Point, Rectangle, Size, Theme, advanced::Renderer, keyboard::{self, Key, Modifiers, key::Named::Control}, mouse, widget::{Canvas, canvas, image::{FilterMethod, Handle}}};

use crate::{Message, primatives::line::Line, tilemap::tilemap::TilemapWorld, tilesets::tileset_collection::TilesetCollection};

pub struct TilesetCanvas {
	world: Rc<RefCell<TilemapWorld>>,
	selection: TilesetSelection
}

pub struct TilesetState {
	selected_tileset: u32,
	selected_tiles: Vec<BitVec<u8>>,
	tile_borders: Vec<Line>,
	left_down: bool,
	control_down: bool,
	mouse_tile_x: Option<u32>,
	mouse_tile_y: Option<u32>,
	pressed_tile_x: Option<u32>,
	pressed_tile_y: Option<u32>,
}

#[derive(Debug, Clone)]
pub struct TilesetSelection {
	pub selected_tileset: u32,
	pub selected_tiles: Vec<BitVec<u8>>,
	pub tile_borders: Vec<Line>
}

impl Default for TilesetState {

	fn default() -> Self {
		Self {
			selected_tileset: 1,
			selected_tiles: Default::default(),
			tile_borders: Default::default(),
			left_down: Default::default(),
			control_down: Default::default(),
			mouse_tile_x: Default::default(),
			mouse_tile_y: Default::default(),
			pressed_tile_x: Default::default(),
			pressed_tile_y: Default::default(),
		}
	}
}

impl<'a> canvas::Program<Message> for TilesetCanvas {
	type State = TilesetState;

	fn draw(
		&self,
		state: &Self::State,
		renderer: &iced::Renderer,
		theme: &Theme,
		bounds: iced::Rectangle,
		_cursor: iced::advanced::mouse::Cursor,
	) -> Vec<canvas::Geometry<iced::Renderer>> {

		let world = self.world.borrow();
		
		let tileset = world.tilesets.get_tileset_by_id(state.selected_tileset);

		if tileset.is_none() {
			return vec![];
		}

		let tileset = tileset.unwrap();

		let mut frame = canvas::Frame::new(renderer, bounds.size());

		let tile_size = Size::new(tileset.tile_width as f32, tileset.tile_height as f32);

		for y in 0..tileset.rows {
			for x in 0..tileset.cols {
			
				let index = y * tileset.cols + x;

				let tile = tileset.get_tile(index).unwrap();

				let tile_image = canvas::Image::new(Handle::from_rgba(tile.width(), tile.height(), tile.take()))
											.filter_method(FilterMethod::Nearest);

				let pos = iced::Point::new(x as f32 * tile_size.width, y as f32 * tile_size.height);

				frame.draw_image(Rectangle::new(pos, tile_size), tile_image);
			}
		}

		for line in &self.selection.tile_borders {
			let path = canvas::Path::line(Point::new((line.start.x - 1.0) * tile_size.width, (line.start.y - 1.0) * tile_size.height), 
												Point::new((line.end.x - 1.0) * tile_size.width, (line.end.y - 1.0) * tile_size.height));

			frame.stroke(&path, canvas::Stroke::default().with_color(theme.palette().primary).with_width(1.0));
		}

		vec![frame.into_geometry()]
	}

	fn update(
		&self,
		state: &mut Self::State,
		event: &iced::Event,
		_bounds: Rectangle,
		_cursor: iced::advanced::mouse::Cursor,
	) -> Option<canvas::Action<Message>>
	{
		match event {
			Event::Mouse(mouse_event) => {
				match mouse_event {
					mouse::Event::ButtonPressed(button) => {
						match button {
							mouse::Button::Left => {
								state.left_down = true;
								state.pressed_tile_x = state.mouse_tile_x;
								state.pressed_tile_y = state.mouse_tile_y;
							},
							_ => {}
						}
					},
					mouse::Event::ButtonReleased(button) => {
						match button {
							mouse::Button::Left => {
								state.left_down = false;

								if let Some(pressed_x) = state.pressed_tile_x &&
									let Some(pressed_y) = state.pressed_tile_y && 
									let Some(mouse_x) = state.mouse_tile_x &&
									let Some(mouse_y) = state.mouse_tile_y {
									
									if pressed_x == mouse_x && pressed_y == mouse_y {
										println!("Set selection! {} {}", mouse_x, mouse_y);
										return Some(canvas::Action::publish(Message::SetTilesetSelection(Point::new(mouse_x as usize, mouse_y as usize), true)));
									}
								}

								return None;
							},
							_ => {}
						}
					},
					mouse::Event::CursorMoved { position } => {
						let world = self.world.borrow();
						let tileset = world.tilesets.get_tileset_by_id(state.selected_tileset);

						if tileset.is_none() || position.x < 0.0 || position.y < 0.0 {
							state.mouse_tile_x = None;
							state.mouse_tile_y = None;
							state.pressed_tile_x = None;
							state.pressed_tile_y = None;
							return None;
						}

						let tileset = tileset.unwrap();

						let mouse_x = position.x as u32 / tileset.tile_width;
						let mouse_y = position.y as u32 / tileset.tile_height;

						if let Some(tile_x) = state.mouse_tile_x &&
							let Some(tile_y) = state.mouse_tile_y &&
							mouse_x == tile_x &&
							mouse_y == tile_y {
							return None;
						}

						state.mouse_tile_x = Some(mouse_x);
						state.mouse_tile_y = Some(mouse_y);

						if !state.left_down {
							return None;
						}

						return Some(canvas::Action::request_redraw());
					}
					_ => {}
				}
			},
			Event::Keyboard(key_event) => {
				match key_event {
					keyboard::Event::ModifiersChanged(modifiers) => {
						state.control_down = modifiers.control();
					},
					_ => {}
				}
			}
			_ => {}
		}

		None
	}

}

impl<'a> TilesetCanvas {

	pub fn view(world: Rc<RefCell<TilemapWorld>>, selection: TilesetSelection) -> Canvas<TilesetCanvas, Message> {
	
		canvas(TilesetCanvas {world, selection}).width(Length::Fill).height(Length::Fill)
	}

	// looking back on this older code, I'm not sure why I commented it
	// Ah, youth...

	// this uses the greedy meshing bitwise algorithm to get the borders 
	// the result will have 2 additional rows and columns as the outside edges
	pub fn update_selection_borders(selection: &mut TilesetSelection) {
		let selection_data = Self::get_border_vecs(&selection.selected_tiles);

		if selection_data.is_none() {
			return;
		}

		let mut selection_data = selection_data.unwrap();

		let mut borders = Self::get_selection_borders(&mut selection_data[0], false); // this one should be horizontal
		borders.extend(Self::get_selection_borders(&mut selection_data[1], true)); // this one should be vertical

		selection.tile_borders = borders;
	}

	fn get_border_vecs(selected_tiles: &Vec<BitVec<u8>>) -> Option<[Vec<BitVec<u8>>; 2]> {
		let rows = selected_tiles.len();
		if rows == 0 {
			return None
		}

		let cols = selected_tiles[0].len();

		let width = cols + 2;
		let height = rows + 2;

		let mut horizontal: Vec<BitVec<u8>> = Vec::with_capacity(height);
		let mut vertical: Vec<BitVec<u8>> = Vec::with_capacity(width);

		// Lsb0 is Least Significant Bit first
		horizontal.push(bitvec![u8, Lsb0; 0; width]);
		vertical.push(bitvec![u8, Lsb0; 0; height]);

		for y in 0..rows {
			let row = horizontal.push_mut(bitvec![u8, Lsb0; 0; width]);
			let row_tiles = &selected_tiles[y];

			for x in 0..cols {

				let cell_data = row_tiles[x];

				// if y is 0, then you need to add a new column to the vertical data
				// otherwise, you can just get the existing column
				// push_mut is pretty neat, I like it
				// I feel like an AI model with the amount of comments I'm writing
				// I'm not an AI, I swear. I just want to remember what the fuck my code does in 2 weeks from now
				let col = if y == 0 {vertical.push_mut(bitvec!(u8, Lsb0; 0; height))} else {&mut vertical[x + 1]};

				// all of the values are offset by one bc of the outside edges
				col.set(y + 1, cell_data);
				row.set(x + 1, cell_data);
			}
		}

		horizontal.push(bitvec![u8, Lsb0; 0; width]);
		vertical.push(bitvec![u8, Lsb0; 0; height]);
	
		return Some([horizontal, vertical]);
	}

	// this edits the data array in place
	// so as to not allocate an additional array
	// optimization!
	fn get_selection_borders(data: &mut Vec<BitVec<u8>>, rotate: bool) -> Vec<Line> {
		let rows = data.len();
		let cols = data[0].len();

		for i in 0..rows {
			let mut left_row = data[i].clone();
			let mut right_row = data[i].clone();

			left_row.shift_end(1);
			let mut left_row = left_row.not();
			left_row.bitand_assign(&data[i]);

			right_row.shift_start(1);
			let mut right_row = right_row.not();
			right_row.bitand_assign(&data[i]);
			right_row.shift_end(1);

			data[i] = left_row.bitor(right_row);
		}

		// generate the LineData now
		let mut res: Vec<Line> = vec![];

		for i in 0..cols {
			for j in 0..rows {
				// if there isn't a border here, skip
				if !data[j][i] {
					continue;
				}

				let start = if 
				rotate {Point::new(j as f32, i as f32)} else {Point::new(i as f32, j as f32)};

				if j == rows - 1 { 
					res.push(Line {
						start: start,
						end: if rotate {Point::new((j + 1) as f32, i as f32)} else {Point::new(i as f32, (j + 1) as f32)}
					});
				}

				let mut line_len = 1;

				for k in (j + 1)..rows {

					if !data[k][i] {
						break;
					}

					line_len += 1;
					// set it to false so it isn't re-iterated upon
					data[k].set(i, false);
				}

				let end = if rotate {Point::new((j + line_len) as f32, i as f32)} else {Point::new(i as f32, (j + line_len) as f32)};

				res.push(Line {
					start: start,
					end: end,
				});
			}
		}

		return res;
	}
}