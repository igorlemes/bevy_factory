use bevy::prelude::*;

use crate::resources::simulation_tick::SimulationTick;

pub fn advance_tick(mut tick: ResMut<SimulationTick>) {
    tick.current_tick = tick.current_tick.wrapping_add(1);
}
