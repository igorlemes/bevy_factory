use bevy::prelude::*;
use bevy::ecs::schedule::ScheduleLabel;

use crate::components::assembler::{Assembler, AssemblerState};
use crate::components::belt::BeltSegment;
use crate::components::direction::Direction;
use crate::components::inserter::Inserter;
use crate::components::inventory::Inventory;
use crate::events::{AssemblerCompleted, BeltOverflow, ItemTransferred};
use crate::ids::{ItemId, RecipeId};
use crate::resources::item_registry::{ItemMetadata, ItemRegistry};
use crate::resources::recipe_registry::{Recipe, RecipeRegistry};
use crate::resources::simulation_tick::SimulationTick;
use crate::sets::FactorySet;
use crate::spatial::{Footprint, GridPosition, SpatialIndex, update_spatial_index};
use crate::systems::assembler::process_assemblers;
use crate::systems::belt::process_belts;
use crate::systems::inserter::process_inserters;
use crate::systems::tick::advance_tick;

#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
pub struct FactorySchedule;

/// Core plugin that registers all factory components, resources, systems and events.
/// Does **not** drive the schedule automatically — use [`FactoryAutoStepPlugin`] for that,
/// or call `world.run_schedule(FactorySchedule)` manually for headless / rollback scenarios.
pub struct FactoryPlugin;

impl Plugin for FactoryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SimulationTick>()
            .init_resource::<ItemRegistry>()
            .init_resource::<RecipeRegistry>()
            .init_resource::<SpatialIndex>()
            .init_schedule(FactorySchedule);

        // Messages
        app.add_message::<AssemblerCompleted>()
            .add_message::<ItemTransferred>()
            .add_message::<BeltOverflow>();

        // Spatial index sync — runs in Update so the index is fresh before
        // FixedUpdate drives the factory schedule.
        app.add_systems(Update, update_spatial_index);

        // Factory systems
        app.add_systems(
            FactorySchedule,
            (
                advance_tick.in_set(FactorySet::TickAdvance),
                process_inserters.in_set(FactorySet::InserterLogic),
                process_assemblers.in_set(FactorySet::ProductionLogic),
                process_belts.in_set(FactorySet::BeltLogistics),
            ),
        );

        app.configure_sets(
            FactorySchedule,
            (
                FactorySet::TickAdvance,
                FactorySet::InserterLogic,
                FactorySet::ProductionLogic,
                FactorySet::BeltLogistics,
            )
                .chain(),
        );

        // Reflect registration
        app.register_type::<ItemId>()
            .register_type::<RecipeId>()
            .register_type::<SimulationTick>()
            .register_type::<ItemRegistry>()
            .register_type::<ItemMetadata>()
            .register_type::<RecipeRegistry>()
            .register_type::<Recipe>()
            .register_type::<Inventory>()
            .register_type::<BeltSegment>()
            .register_type::<Assembler>()
            .register_type::<AssemblerState>()
            .register_type::<Inserter>()
            .register_type::<GridPosition>()
            .register_type::<Footprint>()
            .register_type::<Direction>();
    }
}

/// Convenience plugin that drives [`FactorySchedule`] from Bevy's [`FixedUpdate`] schedule.
/// Simulation speed is therefore decoupled from frame rate.
pub struct FactoryAutoStepPlugin;

impl Plugin for FactoryAutoStepPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, |world: &mut World| {
            world.run_schedule(FactorySchedule);
        });
    }
}
