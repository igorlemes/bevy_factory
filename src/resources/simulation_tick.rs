use bevy::prelude::*;

/// Deterministic simulation tick counter.
#[derive(Resource, Debug, Default, Clone)]
pub struct SimulationTick {
    pub current_tick: u64,
}
