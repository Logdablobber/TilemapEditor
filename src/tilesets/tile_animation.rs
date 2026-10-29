use serde::{ Deserialize, Serialize };

use crate::utils::id::ID;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash, Default)]
pub struct TileAnimation {
    id: ID,
}
