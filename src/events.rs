use bevy::prelude::*;

use crate::ids::{ItemId, RecipeId};

/// Fired when an assembler finishes crafting a recipe.
#[derive(Message, Debug, Clone)]
pub struct AssemblerCompleted {
    pub entity: Entity,
    pub recipe_id: RecipeId,
}

/// Fired when an inserter successfully moves an item.
#[derive(Message, Debug, Clone)]
pub struct ItemTransferred {
    pub from: Entity,
    pub to: Entity,
    pub item_id: ItemId,
}

/// Fired when a belt cannot accept an item because it is full.
#[derive(Message, Debug, Clone)]
pub struct BeltOverflow {
    pub entity: Entity,
}
