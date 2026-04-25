use bevy::prelude::*;
use indexmap::IndexMap;

use crate::ids::ItemId;

/// Global registry mapping an Item ID to its metadata.
#[derive(Resource, Debug, Default, Clone, Reflect)]
#[reflect(Resource)]
pub struct ItemRegistry {
    pub items: IndexMap<ItemId, ItemMetadata>,
}

#[derive(Debug, Clone, Reflect)]
#[reflect(Debug)]
pub struct ItemMetadata {
    pub name: String,
    pub stack_size: u16,
}
