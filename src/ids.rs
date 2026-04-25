use bevy::prelude::*;

/// Unique identifier for an item type.
#[derive(
    Component, Resource, Reflect, Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash,
)]
#[reflect(Component, Resource, Default, Debug, PartialEq)]
pub struct ItemId(pub u32);

/// Unique identifier for a recipe.
#[derive(
    Component, Resource, Reflect, Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash,
)]
#[reflect(Component, Resource, Default, Debug, PartialEq)]
pub struct RecipeId(pub u32);
