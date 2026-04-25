use bevy::prelude::*;
use indexmap::IndexMap;

use crate::ids::{ItemId, RecipeId};

/// Global registry mapping a Recipe ID to its recipe definition.
#[derive(Resource, Debug, Default, Clone, Reflect)]
#[reflect(Resource)]
pub struct RecipeRegistry {
    pub recipes: IndexMap<RecipeId, Recipe>,
}

#[derive(Debug, Clone, Reflect)]
#[reflect(Debug)]
pub struct Recipe {
    pub inputs: Vec<(ItemId, u16)>,
    pub outputs: Vec<(ItemId, u16)>,
    pub processing_ticks: u32,
}
