use std::{ path::PathBuf, rc::Rc, sync::{ Arc, Mutex } };

use iced::{
    Color,
    Point,
    Rectangle,
    Size,
    Task,
    Vector,
    advanced::graphics::geometry,
    widget::{ canvas, image::{ Allocation, FilterMethod, Handle } },
};
use image::Pixel;
use num_traits::Zero;
use serde::{ Deserialize, Serialize };
use smart_default::SmartDefault;
use derivative::Derivative;

use crate::{
    Message,
    log_err,
    tilesets::tile_animation::TileAnimation,
    updating::dialog::DialogsEvent,
    utils::{
        extensions::{ vec::find_pop as _, vector::as_point as _ },
        file::FileConstraint,
        globals,
        id::ID,
        image_loader::{ ImageLoader, ImgBuffer },
    },
    widgets::{
        dialogs::tileset_dialog::TilesetDialogEvent,
        property_editor::property::{
            HasProperties,
            PropertyData,
            PropertyEvent,
            PropertyGroup,
            PropertyValue,
        },
    },
};

#[derive(Derivative, SmartDefault, Serialize, Deserialize)]
#[derivative(Debug, Clone, PartialEq, Hash, Eq)]
pub struct TilesetData {
    pub name: Box<str>,
    pub id: ID,
    /// If a initialization of a [`Tileset`] is attempted when this is [`None`], the [`Tileset::new`] method will return [`None`]
    pub source_file: Option<PathBuf>,

    pub tile_width: u32,
    pub tile_height: u32,

    pub first_guid: usize, // just for serialization
    pub animations: Vec<TileAnimation>,
    #[serde(skip)]
    #[default(true)]
    properties_open: bool,
    #[serde(skip)]
    #[default(true)]
    custom_properties_open: bool,
    #[serde(skip)]
    #[default(false)]
    editing_properties: bool,
    #[derivative(Hash = "ignore")]
    #[derivative(PartialEq = "ignore")]
    pub properties: Vec<PropertyData>,
}

impl TilesetData {
    pub fn new(
        name: Box<str>,
        id: ID,
        source_file: Option<PathBuf>,
        tile_width: u32,
        tile_height: u32,
        first_guid: usize,
        animations: Vec<TileAnimation>
    ) -> Self {
        Self {
            name,
            id,
            source_file,
            tile_width,
            tile_height,
            first_guid,
            animations,
            ..Default::default()
        }
    }

    fn property_event(event: PropertyEvent) -> Message {
        Message::Dialog(DialogsEvent::UpdateDialog(Arc::new(TilesetDialogEvent::Property(event))))
    }
}

impl HasProperties for TilesetData {
    fn get_id(&self) -> ID {
        self.id.clone()
    }

    fn get_properties(&self, _override_id: Option<ID>) -> Vec<PropertyGroup> {
        vec![
            PropertyGroup::new(
                "Tileset",
                self.id.clone(),
                self.properties_open,
                false,
                false,
                vec![
                    PropertyData::new("Name", PropertyValue::String(self.name.clone()), true),
                    PropertyData::new("Id", PropertyValue::String(self.id.to_string().into_boxed_str()), false),
                    PropertyData::new(
                        "File",
                        PropertyValue::File(
                            self.source_file.clone(),
                            vec![FileConstraint::new("Tileset", globals::TILESET_FILE_FORMATS)]
                        ),
                        true
                    ),
                    // TODO: add tileset image preview
                    PropertyData::new(
                        "Tile Width",
                        PropertyValue::Uint(self.tile_width.to_string().into_boxed_str()),
                        true
                    ),
                    PropertyData::new(
                        "Tile Height",
                        PropertyValue::Uint(self.tile_height.to_string().into_boxed_str()),
                        true
                    )
                ],
                Self::property_event
            ),
            PropertyGroup::new(
                "Properties",
                self.id.clone(),
                self.custom_properties_open,
                true,
                self.editing_properties,
                self.properties.clone(),
                Self::property_event
            )
        ]
    }

    fn update_property(&mut self, value: &PropertyData) -> bool {
        match value.name.as_ref() {
            "Name" => {
                if let PropertyValue::String(name) = &value.value {
                    self.name = name.clone();
                    return true;
                }
            }
            "File" => {
                if let PropertyValue::File(file, _) = &value.value {
                    if file.is_some() {
                        self.source_file = file.clone();
                        return true;
                    }
                }
            }
            "Tile Width" => {
                if let PropertyValue::Uint(width) = &value.value {
                    self.tile_width = width.parse().unwrap_or_default();
                    return true;
                }
            }
            "Tile Height" => {
                if let PropertyValue::Uint(height) = &value.value {
                    self.tile_height = height.parse().unwrap_or_default();
                    return true;
                }
            }
            _ => {
                let property_maybe = self.properties
                    .iter_mut()
                    .find(|property| property.id == value.id);

                if let Some(property) = property_maybe {
                    property.value = value.value.clone();
                    return true;
                }

                log_err!("Unknown tileset property '{}'", value.name);
            }
        }

        return false;
    }

    fn toggle_group_open(&mut self, group: Box<str>) {
        match group.as_ref() {
            "Tileset" => {
                self.properties_open = !self.properties_open;
            }
            "Properties" => {
                self.custom_properties_open = !self.custom_properties_open;
            }
			_ => { }
        }
    }

	fn enable_editing(&mut self, group: Box<str>) {
		if group.as_ref() != "Properties" {
			return;
		}

		self.editing_properties = true;
	}

	fn disable_editing(&mut self, group: Box<str>) {
		if group.as_ref() != "Properties" {
			return;
		}

		self.editing_properties = false;
	}

	fn reset_editing(&mut self) {
		self.editing_properties = false;
	}

    fn add_property(&mut self, group: Box<str>, value: &PropertyData) {
        if group.as_ref() != "Properties" {
            return;
        }

        self.properties.push(value.clone());
    }

    fn rename_property(&mut self, group: Box<str>, prop_id: &ID, new_name: Box<str>) {
        if group.as_ref() != "Properties" {
            return;
        }

        let property_maybe = self.properties.iter_mut().find(|prop| prop.id == *prop_id);

        if let Some(property) = property_maybe {
            property.name = new_name;
        }
    }

    fn remove_property(&mut self, group: Box<str>, prop_id: &ID) {
        if group.as_ref() != "Properties" {
            return;
        }

        let _ = self.properties.find_pop(|prop| prop.id == *prop_id);
    }
}

#[derive(Debug, Default, Clone)]
pub struct TilesetImage {
    pub source_file: PathBuf,
    pub source: Arc<ImgBuffer>,
    pub alloc: Arc<Mutex<Option<Allocation>>>,
}
#[derive(Debug, Default, Clone)]
pub struct Tileset {
    pub name: Box<str>,
    pub id: ID,
    pub cols: u32,
    pub rows: u32,
    pub image: TilesetImage,
    tile_average_colors: Rc<Vec<Option<Color>>>,
    pub tile_height: u32,
    pub tile_width: u32,
    pub first_guid: usize,
    pub animations: Vec<TileAnimation>,
}

impl Tileset {
    pub fn new(mut data: TilesetData) -> Option<Self> {
        if data.tile_width < 1 {
            data.tile_width = 1;
        }

        if data.tile_height < 1 {
            data.tile_height = 1;
        }

        if data.source_file.is_none() {
            return None;
        }

        let image = ImageLoader::load(
            &data.source_file.clone().unwrap().into_string().unwrap(),
            false
        );

        if image.is_none() {
            return None;
        }

        let tileset_image = TilesetImage {
            source_file: data.source_file.to_owned().unwrap(),
            source: Arc::new(image.unwrap()),
            alloc: Arc::new(Mutex::new(None)),
        };

        return Some(Self::with_source(data, tileset_image));
    }

    pub fn with_source(data: TilesetData, source: TilesetImage) -> Self {
        let source_image = &source.source;

        let tile_width = if data.tile_width.is_zero() {
            globals::DEFAULT_TILE_WIDTH as u32
        } else {
            data.tile_width
        };

        let tile_height = if data.tile_height.is_zero() {
            globals::DEFAULT_TILE_HEIGHT as u32
        } else {
            data.tile_height
        };

        let cols = source_image.width() / tile_width;
        let rows = source_image.height() / tile_height;

        let mut tile_average_colors = Vec::with_capacity((cols * rows) as usize);

        for y in 0..rows {
            for x in 0..cols {
                let mut total_red = 0.0;
                let mut total_green = 0.0;
                let mut total_blue = 0.0;
                let mut pixel_count = 0.0_f32;

                for y1 in 0..data.tile_height {
                    for x1 in 0..data.tile_width {
                        let x_pos = x * tile_width + x1;
                        let y_pos = y * tile_height + y1;

                        let pixel = source_image.get_pixel(x_pos, y_pos);

                        if pixel.alpha() == 0 {
                            continue;
                        }

                        // divide alpha by 255^2 so that I don't have to divide
                        // each of the other components too
                        let alpha_f32 = (pixel.alpha() as f32) / (255.0 * 255.0);
                        total_red += (pixel[0] as f32) * alpha_f32;
                        total_green += (pixel[1] as f32) * alpha_f32;
                        total_blue += (pixel[2] as f32) * alpha_f32;
                        pixel_count += 1.0;
                    }
                }

                if pixel_count == 0.0 {
                    tile_average_colors.push(None);
                    continue;
                }

                let color = Color::from_rgba(
                    total_red / pixel_count,
                    total_green / pixel_count,
                    total_blue / pixel_count,
                    1.0
                );

                tile_average_colors.push(Some(color));
            }
        }

        return Self::with_averages(data, source, Rc::new(tile_average_colors));
    }

    pub fn with_averages(
        data: TilesetData,
        source: TilesetImage,
        averages: Rc<Vec<Option<Color>>>
    ) -> Self {
        let tile_width = if data.tile_width.is_zero() {
            globals::DEFAULT_TILE_WIDTH as u32
        } else {
            data.tile_width
        };

        let tile_height = if data.tile_height.is_zero() {
            globals::DEFAULT_TILE_HEIGHT as u32
        } else {
            data.tile_height
        };

        let cols = source.source.width() / tile_width;
        let rows = source.source.height() / tile_height;

        return Self {
            name: data.name,
            id: data.id,
            cols: cols,
            rows: rows,
            image: source,
            tile_average_colors: averages,
            tile_height: tile_height,
            tile_width: tile_width,
            first_guid: 1, // this will get set in TileSetCollection
            animations: data.animations,
        };
    }

    pub fn init(&self) -> Task<Message> {
        if self.image.alloc.lock().unwrap().is_some() {
            return Task::none();
        }

        let handle = Handle::from_rgba(
            self.image.source.width(),
            self.image.source.height(),
            self.image.source.as_raw().to_owned()
        );

        let alloc_clone = self.image.alloc.clone();

        return iced::widget::image::allocate(handle).map(move |alloc_res| {
            if let Ok(alloc) = alloc_res {
                let mut alloc_lock = alloc_clone.lock().unwrap();

                *alloc_lock = Some(alloc);
            }
            Message::None
        });
    }

    pub fn draw_tile(
        &self,
        frame: &mut canvas::Frame,
        tile_id: u32,
        pos: Vector,
        bounds: &Rectangle
    ) {
        let alloc_lock = self.image.alloc.lock().unwrap();

        if let Some(source) = alloc_lock.as_ref() {
            let x = ((tile_id % self.cols) * self.tile_width) as f32;
            let y = ((tile_id / self.cols) * self.tile_height) as f32;

            let size = Size::new(
                (self.tile_width * self.cols) as f32,
                (self.tile_height * self.rows) as f32
            );

            let image_bounds = Rectangle::new(Point::new(-x, -y) + pos, size);

            let clip_bounds = Rectangle::new(
                pos.as_point(),
                Size::new(self.tile_width as f32, self.tile_height as f32)
            ).intersection(bounds);

            if clip_bounds.is_none() {
                return;
            }

            let image = geometry::Image
                ::new(source.handle())
                .filter_method(FilterMethod::Nearest)
                .snap(true);

            frame.with_clip(clip_bounds.unwrap(), |frame| {
                frame.draw_image(image_bounds, image);
            });
        }
    }

    pub fn get_averages(&self) -> Rc<Vec<Option<Color>>> {
        self.tile_average_colors.clone()
    }

    pub fn get_tile_average(&self, index: usize) -> Option<Color> {
        self.tile_average_colors[index]
    }

    pub fn count(&self) -> usize {
        (self.cols * self.rows) as usize
    }
}

impl std::fmt::Display for Tileset {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}

impl std::fmt::Display for TilesetData {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}

impl From<&Tileset> for TilesetData {
    fn from(value: &Tileset) -> Self {
        Self {
            name: value.name.clone(),
            id: value.id,
            source_file: Some(value.image.source_file.to_owned()),
            tile_height: value.tile_height,
            tile_width: value.tile_width,
            first_guid: value.first_guid,
            animations: value.animations.clone(),
            ..Default::default()
        }
    }
}

impl From<&TilesetData> for Tileset {
    fn from(value: &TilesetData) -> Self {
        Self::new(value.clone()).expect(
            format!("Failed to load tileset with source file {:?}", value.source_file).as_str()
        )
    }
}

impl From<TilesetData> for Tileset {
    fn from(value: TilesetData) -> Self {
        let source = value.source_file.clone();

        Self::new(value).expect(
            format!("Failed to load tileset with source file {:?}", source).as_str()
        )
    }
}

impl Serialize for Tileset {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error> where S: serde::Serializer {
        let data = TilesetData::from(self);

        data.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Tileset {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error> where D: serde::Deserializer<'de> {
        let data = TilesetData::deserialize(deserializer);

        data.map(|tileset_data| tileset_data.into())
    }
}
