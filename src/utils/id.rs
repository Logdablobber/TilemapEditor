use std::{ marker::PhantomData, str::FromStr };

use rand::{ Rng, rngs::StdRng };
use rand_seeder::Seeder;
use serde::{ Deserialize, Serialize, de::{ Unexpected, Visitor } };
use uuid::{ Builder, Uuid };

use crate::log_err;

struct IDVisiter {
    marker: PhantomData<fn() -> ID>,
}

impl IDVisiter {
    pub fn new() -> Self {
        Self {
            marker: PhantomData,
        }
    }
}

impl<'de> Visitor<'de> for IDVisiter {
    type Value = ID;

    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        formatter.write_str("A Uuid as String")
    }

    fn visit_str<E>(self, v: &str) -> Result<Self::Value, E> where E: serde::de::Error {
        let uuid = Uuid::from_str(v);

        uuid.map(|id| ID::Uuid(id)).map_err(|_| E::invalid_value(Unexpected::Str(v), &self))
    }
}

#[derive(PartialEq, Eq, Clone, Copy, Hash, Debug, Default)]
pub enum ID {
    Uuid(Uuid),
    #[default]
    Uninitialized,
}

impl ID {
    /// Gets the value of the [`ID`], panics if it is uninitialized
    pub fn value(&self) -> &Uuid {
        if let ID::Uuid(uuid) = self {
            return uuid;
        }

        panic!("Uuid is not initialized");
    }

    /// Set the [`ID`] to a new unique [`ID`] if it is [`ID::Uninitialized`]
    pub fn init(&mut self) {
        if matches!(self, ID::Uninitialized) {
            *self = Self::unique();
        }
    }

    pub fn unique() -> Self {
        Uuid::new_v4().into()
    }

    /// Creates a new [`ID`] using a string as the seed
    pub fn from_string(string: &str) -> Self {
        let mut r: StdRng = Seeder::from(string).into_rng();

        let mut bytes: [u8; 16] = [0; 16];
        r.fill_bytes(&mut bytes);

        Builder::from_bytes(bytes).into_uuid().into()
    }

    /// Creates a new uninitialized ID
    pub fn new() -> Self {
        Self::Uninitialized
    }
}

impl Serialize for ID {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error> where S: serde::Serializer {
        if let ID::Uuid(uuid) = self {
            return serializer.serialize_str(&uuid.to_string());
        }

        log_err!("Tried to serialize and uninitialized ID");
        serializer.serialize_str("")
    }
}

impl<'de> Deserialize<'de> for ID {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error> where D: serde::Deserializer<'de> {
        deserializer.deserialize_str(IDVisiter::new())
    }
}

impl From<Uuid> for ID {
    fn from(value: Uuid) -> Self {
        Self::Uuid(value)
    }
}

impl std::fmt::Display for ID {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let ID::Uuid(uuid) = self { uuid.fmt(f) } else { f.write_str("Uninitialized") }
    }
}
