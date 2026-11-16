use std::{ cell::RefCell, cmp::{ max, min }, ops::{ BitAndAssign, BitOr, Not }, rc::Rc };

use bitvec::{ bitvec, order::Lsb0, vec::BitVec };
use iced::{
    Element, Event, Length, Point, Rectangle, Size, Vector, advanced::{ Renderer, Widget, graphics::geometry::Renderer as _, layout, widget }, keyboard, mouse, widget::canvas,
};

use crate::{
    Message, TilesetEvent, primitives::line::Line, theme::Theme, tilemap::tilemap_world::TilemapWorld, utils::id::ID,
};

pub struct TilesetCanvas {
    world: Rc<RefCell<TilemapWorld>>,
    selection: TilesetSelection,
}

pub struct TilesetState {
    left_down: bool,
    control_down: bool,
    mouse_tile_x: Option<u32>,
    mouse_tile_y: Option<u32>,
    pressed_tile_x: Option<u32>,
    pressed_tile_y: Option<u32>,
}

#[derive(Debug, Clone, Default)]
pub struct TilesetSelection {
    pub selected_tileset: ID,
    pub selected_tiles: Vec<BitVec<u8>>,
    pub tile_borders: Vec<Line>,
}

impl Default for TilesetState {
    fn default() -> Self {
        Self {
            left_down: Default::default(),
            control_down: Default::default(),
            mouse_tile_x: Default::default(),
            mouse_tile_y: Default::default(),
            pressed_tile_x: Default::default(),
            pressed_tile_y: Default::default(),
        }
    }
}

impl<'a> Widget<Message, Theme, iced::Renderer> for TilesetCanvas {
    fn tag(&self) -> iced::advanced::widget::tree::Tag {
        struct Marker;
        return widget::tree::Tag::of::<Marker>();
    }

    fn state(&self) -> widget::tree::State {
        return widget::tree::State::new(TilesetState::default());
    }

    fn size(&self) -> Size<Length> {
        return Size::new(Length::Fill, Length::Fill);
    }

    fn layout(
        &mut self,
        _tree: &mut iced::advanced::widget::Tree,
        _renderer: &iced::Renderer,
        _limits: &iced::advanced::layout::Limits
    ) -> iced::advanced::layout::Node {
        let world = self.world.borrow();

        let tileset = world.tilesets.get_tileset_by_id(self.selection.selected_tileset);

        if tileset.is_none() {
            return layout::Node::default();
        }

        let tileset = tileset.unwrap();

        let width = (tileset.cols * tileset.tile_width) as f32;
        let height = (tileset.rows * tileset.tile_height) as f32;

        let size = Size::new(width, height);

        return layout::Node::new(size);
    }

    fn draw(
        &self,
        tree: &iced::advanced::widget::Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        _style: &iced::advanced::renderer::Style,
        layout: iced::advanced::Layout<'_>,
        _cursor: iced::advanced::mouse::Cursor,
        viewport: &Rectangle
    ) {
        let state = tree.state.downcast_ref::<TilesetState>();
        let bounds = layout.bounds();

        let world = self.world.borrow();

        let tileset = world.tilesets.get_tileset_by_id(self.selection.selected_tileset);

        if tileset.is_none() {
            return;
        }

        let tileset = tileset.unwrap();

        let tile_size = Size::new(tileset.tile_width as f32, tileset.tile_height as f32);

        let viewport = *viewport - Vector::new(bounds.x, bounds.y);

        renderer.with_translation(Vector::new(bounds.x, bounds.y), |renderer| {
            renderer.with_layer(viewport, |renderer| {
                let mut frame = canvas::Frame::new(renderer, bounds.size());

                for y in 0..tileset.rows {
                    for x in 0..tileset.cols {
                        let index = y * tileset.cols + x;

                        let pos = iced::Vector::new(
                            (x as f32) * tile_size.width,
                            (y as f32) * tile_size.height
                        );

                        tileset.draw_tile(&mut frame, index, pos, &viewport);
                    }
                }

                renderer.draw_geometry(frame.into_geometry());
            });

            renderer.with_layer(viewport, |renderer| {
                let mut frame = canvas::Frame::new(renderer, bounds.size());

                for line in &self.selection.tile_borders {
                    let path = canvas::Path::line(
                        Point::new(
                            (line.start.x - 1.0) * tile_size.width,
                            (line.start.y - 1.0) * tile_size.height
                        ),
                        Point::new(
                            (line.end.x - 1.0) * tile_size.width,
                            (line.end.y - 1.0) * tile_size.height
                        )
                    );

                    frame.stroke(
                        &path,
                        canvas::Stroke
                            ::default()
                            .with_color(theme.primary_color)
                            .with_width(1.5)
                    );
                }

                if
                    let Some(pressed_x) = state.pressed_tile_x &&
                    let Some(pressed_y) = state.pressed_tile_y &&
                    let Some(mouse_x) = state.mouse_tile_x &&
                    let Some(mouse_y) = state.mouse_tile_y &&
                    (mouse_x != pressed_x || mouse_y != pressed_y)
                {
                    let start_x = max(min(mouse_x, pressed_x), 0);
                    let start_y = max(min(mouse_y, pressed_y), 0);
                    let width = min(mouse_x.abs_diff(pressed_x) + 1, tileset.cols - start_x) as f32;
                    let height = min(
                        mouse_y.abs_diff(pressed_y) + 1,
                        tileset.rows - start_y
                    ) as f32;

                    frame.stroke_rectangle(
                        Point::new(
                            (start_x as f32) * tile_size.width,
                            (start_y as f32) * tile_size.height
                        ),
                        Size::new(width * tile_size.width, height * tile_size.height),
                        canvas::Stroke
                            ::default()
                            .with_color(theme.primary_color)
                            .with_width(1.0)
                    );
                }

                renderer.draw_geometry(frame.into_geometry());
            });
        });
    }

    fn update(
        &mut self,
        tree: &mut widget::Tree,
        event: &Event,
        _layout: layout::Layout<'_>,
        _cursor: iced::advanced::mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn iced::advanced::Clipboard,
        shell: &mut iced::advanced::Shell<'_, Message>,
        _viewport: &Rectangle
    ) {
        let state = tree.state.downcast_mut::<TilesetState>();

        match event {
            Event::Mouse(mouse_event) => {
                match mouse_event {
                    mouse::Event::ButtonPressed(button) => {
                        match button {
                            mouse::Button::Left => {
                                state.left_down = true;
                                state.pressed_tile_x = state.mouse_tile_x;
                                state.pressed_tile_y = state.mouse_tile_y;
                            }
                            _ => {}
                        }
                    }
                    mouse::Event::ButtonReleased(button) => {
                        match button {
                            mouse::Button::Left => {
                                state.left_down = false;

                                if
                                    let Some(pressed_x) = state.pressed_tile_x &&
                                    let Some(pressed_y) = state.pressed_tile_y &&
                                    let Some(mouse_x) = state.mouse_tile_x &&
                                    let Some(mouse_y) = state.mouse_tile_y
                                {
                                    state.pressed_tile_x = None;
                                    state.pressed_tile_y = None;

                                    if pressed_x == mouse_x && pressed_y == mouse_y {
                                        if state.control_down {
                                            shell.publish(
                                                Message::Tileset(
                                                    TilesetEvent::ToggleTilesetSelection(
                                                        Point::new(
                                                            mouse_x as usize,
                                                            mouse_y as usize
                                                        )
                                                    )
                                                )
                                            );
                                            return;
                                        }
                                        shell.publish(
                                            Message::Tileset(
                                                TilesetEvent::SetTilesetSelection(
                                                    Point::new(mouse_x as usize, mouse_y as usize),
                                                    true
                                                )
                                            )
                                        );
                                        return;
                                    }

                                    if !state.control_down {
                                        // suppress update
                                        shell.publish(
                                            Message::Tileset(
                                                TilesetEvent::ClearTilesetSelection(true)
                                            )
                                        );
                                    }

                                    shell.publish(
                                        Message::Tileset(
                                            TilesetEvent::SetTilesetRect(
                                                Point::new(pressed_x as usize, pressed_y as usize),
                                                Point::new(mouse_x as usize, mouse_y as usize),
                                                true
                                            )
                                        )
                                    );
                                    return;
                                }

                                state.pressed_tile_x = None;
                                state.pressed_tile_y = None;
                            }
                            _ => {}
                        }
                    }
                    mouse::Event::CursorMoved { position } => {
                        let world = self.world.borrow();
                        let tileset = world.tilesets.get_tileset_by_id(
                            self.selection.selected_tileset
                        );

                        if tileset.is_none() || position.x < 0.0 || position.y < 0.0 {
                            state.mouse_tile_x = None;
                            state.mouse_tile_y = None;
                            state.pressed_tile_x = None;
                            state.pressed_tile_y = None;
                            return;
                        }

                        let tileset = tileset.unwrap();

                        let mouse_x = (position.x as u32) / tileset.tile_width;
                        let mouse_y = (position.y as u32) / tileset.tile_height;

                        if
                            let Some(tile_x) = state.mouse_tile_x &&
                            let Some(tile_y) = state.mouse_tile_y &&
                            mouse_x == tile_x &&
                            mouse_y == tile_y
                        {
                            return;
                        }

                        state.mouse_tile_x = Some(mouse_x);
                        state.mouse_tile_y = Some(mouse_y);

                        if !state.left_down {
                            return;
                        }

                        shell.request_redraw();
                    }
                    _ => {}
                }
            }
            Event::Keyboard(key_event) => {
                match key_event {
                    keyboard::Event::ModifiersChanged(modifiers) => {
                        state.control_down = modifiers.control();
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

impl<'a> TilesetCanvas {
    pub fn view(world: Rc<RefCell<TilemapWorld>>, selection: TilesetSelection) -> TilesetCanvas {
        TilesetCanvas { world, selection }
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
            return None;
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
                let col = if y == 0 {
                    vertical.push_mut(bitvec!(u8, Lsb0; 0; height))
                } else {
                    &mut vertical[x + 1]
                };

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

                let start = if rotate {
                    Point::new(j as f32, i as f32)
                } else {
                    Point::new(i as f32, j as f32)
                };

                if j == rows - 1 {
                    res.push(Line {
                        start: start,
                        end: if rotate {
                            Point::new((j + 1) as f32, i as f32)
                        } else {
                            Point::new(i as f32, (j + 1) as f32)
                        },
                    });
                }

                let mut line_len = 1;

                for k in j + 1..rows {
                    if !data[k][i] {
                        break;
                    }

                    line_len += 1;
                    // set it to false so it isn't re-iterated upon
                    data[k].set(i, false);
                }

                let end = if rotate {
                    Point::new((j + line_len) as f32, i as f32)
                } else {
                    Point::new(i as f32, (j + line_len) as f32)
                };

                res.push(Line {
                    start: start,
                    end: end,
                });
            }
        }

        return res;
    }
}

impl<'a> Into<Element<'a, Message, Theme, iced::Renderer>> for TilesetCanvas {
	fn into(self) -> Element<'a, Message, Theme, iced::Renderer> {
		Element::new(self)
	}
}