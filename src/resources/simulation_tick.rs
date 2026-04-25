use bevy::prelude::*;

/// Deterministic simulation tick counter.
#[derive(Resource, Debug, Default, Clone, Reflect)]
#[reflect(Resource)]
pub struct SimulationTick {
    pub current_tick: u64,
}
