use std::{ marker::PhantomData, str::FromStr };

use serde::{ Deserialize, Serialize, de::{ Unexpected, Visitor } };
use uuid::Uuid;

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

        uuid.map(|id| ID(id)).map_err(|_| E::invalid_value(Unexpected::Str(v), &self))
    }
}

#[derive(PartialEq, Eq, Clone, Copy, Hash, Debug, Default)]
pub struct ID(Uuid);

impl Serialize for ID {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error> where S: serde::Serializer {
        serializer.serialize_str(&self.0.to_string())
    }
}

impl<'de> Deserialize<'de> for ID {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error> where D: serde::Deserializer<'de> {
        deserializer.deserialize_str(IDVisiter::new())
    }
}

impl From<Uuid> for ID {
    fn from(value: Uuid) -> Self {
        Self(value)
    }
}

impl std::fmt::Display for ID {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

pub fn unique() -> ID {
    Uuid::new_v4().into()
}
