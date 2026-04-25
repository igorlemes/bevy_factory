use bevy::prelude::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssemblerState {
    Idle,
    Working,
    OutputFull,
    MissingInput,
}

#[derive(Component, Debug, Clone)]
pub struct Assembler {
    pub current_recipe: Option<u32>,
    pub progress_ticks: u32,
    pub state: AssemblerState,
}
