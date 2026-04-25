use bevy::prelude::*;
use std::collections::HashMap;

/// Global registry mapping an Item ID to its metadata.
#[derive(Resource, Debug, Default, Clone)]
pub struct ItemRegistry {
    pub items: HashMap<u32, ItemMetadata>,
}

#[derive(Debug, Clone)]
pub struct ItemMetadata {
    pub name: String,
    pub stack_size: u16,
}
