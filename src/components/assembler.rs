use bevy::prelude::*;

use crate::ids::RecipeId;

#[derive(Debug, Clone, PartialEq, Eq, Reflect)]
#[reflect(Debug, PartialEq)]
pub enum AssemblerState {
    Idle,
    Working,
    OutputFull,
    MissingInput,
}

#[derive(Component, Debug, Clone, Reflect)]
#[reflect(Component)]
pub struct Assembler {
    pub current_recipe: Option<RecipeId>,
    pub progress_ticks: u32,
    pub state: AssemblerState,
}
