use bevy::prelude::*;
use std::collections::HashMap;

/// Global registry mapping a Recipe ID to its recipe definition.
#[derive(Resource, Debug, Default, Clone)]
pub struct RecipeRegistry {
    pub recipes: HashMap<u32, Recipe>,
}

#[derive(Debug, Clone)]
pub struct Recipe {
    pub inputs: Vec<(u32, u16)>,
    pub outputs: Vec<(u32, u16)>,
    pub processing_ticks: u32,
}
