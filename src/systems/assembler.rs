use bevy::prelude::*;

use crate::components::assembler::{Assembler, AssemblerState};
use crate::components::inventory::Inventory;
use crate::events::AssemblerCompleted;
use crate::resources::recipe_registry::RecipeRegistry;

pub fn process_assemblers(
    mut query: Query<(Entity, &mut Assembler, &mut Inventory)>,
    recipes: Res<RecipeRegistry>,
    mut completed: MessageWriter<AssemblerCompleted>,
) {
    for (entity, mut assembler, mut inventory) in &mut query {
        let Some(recipe_id) = assembler.current_recipe else {
            assembler.state = AssemblerState::Idle;
            continue;
        };

        let Some(recipe) = recipes.recipes.get(&recipe_id) else {
            continue;
        };

        // Can we fit the outputs?
        let can_output = recipe
            .outputs
            .iter()
            .all(|(item_id, count)| inventory.can_add(*item_id, *count));

        if !can_output {
            assembler.state = AssemblerState::OutputFull;
            continue;
        }

        // Do we have enough inputs?
        let has_inputs = recipe
            .inputs
            .iter()
            .all(|(item_id, count)| inventory.slots.get(item_id).copied().unwrap_or(0) >= *count);

        if !has_inputs {
            assembler.state = AssemblerState::MissingInput;
            continue;
        }

        if assembler.state != AssemblerState::Working {
            assembler.state = AssemblerState::Working;
        }

        assembler.progress_ticks += 1;

        if assembler.progress_ticks >= recipe.processing_ticks {
            // Consume inputs
            for (item_id, count) in &recipe.inputs {
                inventory.remove(*item_id, *count);
            }
            // Produce outputs
            for (item_id, count) in &recipe.outputs {
                inventory.add(*item_id, *count);
            }
            assembler.progress_ticks = 0;

            completed.write(AssemblerCompleted {
                entity,
                recipe_id,
            });
        }
    }
}
