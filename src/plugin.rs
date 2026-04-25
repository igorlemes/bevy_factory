use bevy::prelude::*;
use bevy::ecs::schedule::ScheduleLabel;
use crate::resources::simulation_tick::SimulationTick;
use crate::resources::item_registry::ItemRegistry;
use crate::resources::recipe_registry::RecipeRegistry;
use crate::sets::FactorySet;
use crate::systems::tick::advance_tick;
use crate::systems::assembler::process_assemblers;
use crate::systems::inserter::process_inserters;
use crate::systems::belt::process_belts;

#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
pub struct FactorySchedule;

pub struct FactoryPlugin;

impl Plugin for FactoryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SimulationTick>()
            .init_resource::<ItemRegistry>()
            .init_resource::<RecipeRegistry>()
            .init_schedule(FactorySchedule);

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

        // Drive the factory schedule every frame/update so it runs lock-step.
        app.add_systems(Update, |world: &mut World| {
            world.run_schedule(FactorySchedule);
        });
    }
}
