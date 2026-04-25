use bevy::prelude::*;

use crate::components::assembler::{Assembler, AssemblerState};
use crate::components::belt::{BeltSegment, FIXED_ONE, MIN_ITEM_SPACING};
use crate::components::inserter::Inserter;
use crate::components::inventory::Inventory;
use crate::events::AssemblerCompleted;
use crate::ids::{ItemId, RecipeId};
use crate::plugin::{FactoryAutoStepPlugin, FactoryPlugin, FactorySchedule};
use crate::resources::item_registry::{ItemMetadata, ItemRegistry};
use crate::resources::recipe_registry::{Recipe, RecipeRegistry};

fn setup_test_app() -> App {
    let mut app = App::new();

    // Minimal headless setup: just enough for schedules to run.
    app.add_plugins((
        bevy::app::ScheduleRunnerPlugin::default(),
        bevy::asset::AssetPlugin::default(),
    ));

    app.add_plugins((FactoryPlugin, FactoryAutoStepPlugin));

    // Seed registries
    let mut item_reg = ItemRegistry::default();
    item_reg.items.insert(
        ItemId(1),
        ItemMetadata {
            name: "Iron Ore".into(),
            stack_size: 100,
        },
    );
    item_reg.items.insert(
        ItemId(2),
        ItemMetadata {
            name: "Iron Plate".into(),
            stack_size: 100,
        },
    );
    app.insert_resource(item_reg);

    let mut recipe_reg = RecipeRegistry::default();
    recipe_reg.recipes.insert(
        RecipeId(1),
        Recipe {
            inputs: vec![(ItemId(1), 2)],
            outputs: vec![(ItemId(2), 1)],
            processing_ticks: 2,
        },
    );
    app.insert_resource(recipe_reg);

    app
}

fn step_factory(app: &mut App) {
    app.world_mut().run_schedule(FactorySchedule);
}

#[test]
fn test_assembler_produces_output() {
    let mut app = setup_test_app();

    let assembler = app
        .world_mut()
        .spawn((
            Inventory::new(100),
            Assembler {
                current_recipe: Some(RecipeId(1)),
                progress_ticks: 0,
                state: AssemblerState::Idle,
            },
        ))
        .id();

    // Feed inputs
    {
        let mut inv = app
            .world_mut()
            .query::<&mut Inventory>()
            .get_mut(app.world_mut(), assembler)
            .unwrap();
        inv.add(ItemId(1), 4);
    }

    // 1 tick to recognise state + 2 ticks of work = at least 3 updates for first output
    for _ in 0..5 {
        step_factory(&mut app);
    }

    let inv = app
        .world_mut()
        .query::<&Inventory>()
        .get(app.world(), assembler)
        .unwrap();
    assert!(
        inv.slots.get(&ItemId(2)).copied().unwrap_or(0) > 0,
        "Assembler should have produced at least one Iron Plate"
    );
}

#[test]
fn test_inserter_moves_item_from_inventory_to_belt() {
    let mut app = setup_test_app();

    let source = app.world_mut().spawn(Inventory::new(100)).id();
    let target = app.world_mut().spawn(BeltSegment::new(1.0)).id();

    // Seed source inventory
    {
        let mut inv = app
            .world_mut()
            .query::<&mut Inventory>()
            .get_mut(app.world_mut(), source)
            .unwrap();
        inv.add(ItemId(1), 1);
    }

    app.world_mut().spawn(Inserter {
        source,
        target,
        held_item: None,
        transfer_rate_ticks: 1,
        current_cooldown: 0,
    });

    // Tick 1: grab item from source into held_item
    // Tick 2: cooldown decrements
    // Tick 3: place item into target
    for _ in 0..6 {
        step_factory(&mut app);
    }

    let belt = app
        .world_mut()
        .query::<&BeltSegment>()
        .get(app.world(), target)
        .unwrap();
    assert!(
        belt.buffer.iter().any(|(id, _)| *id == ItemId(1)),
        "Item should have been transferred to the belt"
    );
}

#[test]
fn test_belt_to_belt_handoff() {
    let mut app = setup_test_app();

    let belt_a = app
        .world_mut()
        .spawn(BeltSegment::new(2.0))
        .id();
    let belt_b = app
        .world_mut()
        .spawn(BeltSegment::new(2.0))
        .id();

    // Link belt_a -> belt_b
    {
        let mut a = app
            .world_mut()
            .query::<&mut BeltSegment>()
            .get_mut(app.world_mut(), belt_a)
            .unwrap();
        a.next_belt = Some(belt_b);
        a.buffer.push_back((ItemId(1), FIXED_ONE - MIN_ITEM_SPACING));
    }

    // Step until item transfers
    for _ in 0..10 {
        step_factory(&mut app);
    }

    let a = app
        .world_mut()
        .query::<&BeltSegment>()
        .get(app.world(), belt_a)
        .unwrap();
    let a_empty = a.buffer.is_empty();
    let b = app
        .world_mut()
        .query::<&BeltSegment>()
        .get(app.world(), belt_b)
        .unwrap();
    let b_has_item = b.buffer.iter().any(|(id, _)| *id == ItemId(1));

    assert!(a_empty, "Belt A should be empty after handoff");
    assert!(
        b_has_item,
        "Belt B should contain the transferred item"
    );
}

#[test]
fn test_assembler_state_transitions() {
    let mut app = setup_test_app();

    let assembler = app
        .world_mut()
        .spawn((
            Inventory::new(100),
            Assembler {
                current_recipe: Some(RecipeId(1)),
                progress_ticks: 0,
                state: AssemblerState::Idle,
            },
        ))
        .id();

    // No inputs → MissingInput
    step_factory(&mut app);
    {
        let asm = app
            .world_mut()
            .query::<&Assembler>()
            .get(app.world(), assembler)
            .unwrap();
        assert_eq!(asm.state, AssemblerState::MissingInput);
    }

    // Add inputs → Working
    {
        let mut inv = app
            .world_mut()
            .query::<&mut Inventory>()
            .get_mut(app.world_mut(), assembler)
            .unwrap();
        inv.add(ItemId(1), 10);
    }
    step_factory(&mut app);
    {
        let asm = app
            .world_mut()
            .query::<&Assembler>()
            .get(app.world(), assembler)
            .unwrap();
        assert_eq!(asm.state, AssemblerState::Working);
    }

    // Fill inventory to capacity → OutputFull
    {
        let mut inv = app
            .world_mut()
            .query::<&mut Inventory>()
            .get_mut(app.world_mut(), assembler)
            .unwrap();
        // Fill to near max so output won't fit
        for _ in 0..99 {
            inv.add(ItemId(2), 1);
        }
    }
    step_factory(&mut app);
    {
        let asm = app
            .world_mut()
            .query::<&Assembler>()
            .get(app.world(), assembler)
            .unwrap();
        assert_eq!(asm.state, AssemblerState::OutputFull);
    }
}

#[test]
fn test_assembler_emits_completed_event() {
    let mut app = setup_test_app();

    let assembler = app
        .world_mut()
        .spawn((
            Inventory::new(100),
            Assembler {
                current_recipe: Some(RecipeId(1)),
                progress_ticks: 0,
                state: AssemblerState::Idle,
            },
        ))
        .id();

    {
        let mut inv = app
            .world_mut()
            .query::<&mut Inventory>()
            .get_mut(app.world_mut(), assembler)
            .unwrap();
        inv.add(ItemId(1), 10);
    }

    for _ in 0..10 {
        step_factory(&mut app);
    }

    let events: Vec<AssemblerCompleted> = app
        .world_mut()
        .resource_mut::<Messages<AssemblerCompleted>>()
        .drain()
        .collect();

    assert!(
        events.iter().any(|e| e.entity == assembler && e.recipe_id == RecipeId(1)),
        "Assembler should emit AssemblerCompleted event"
    );
}

#[test]
fn test_inserter_cooldown_timing() {
    let mut app = setup_test_app();

    let source = app.world_mut().spawn(Inventory::new(100)).id();
    let target = app.world_mut().spawn(Inventory::new(100)).id();

    {
        let mut inv = app
            .world_mut()
            .query::<&mut Inventory>()
            .get_mut(app.world_mut(), source)
            .unwrap();
        inv.add(ItemId(1), 2);
    }

    app.world_mut().spawn(Inserter {
        source,
        target,
        held_item: None,
        transfer_rate_ticks: 3,
        current_cooldown: 0,
    });

    // Tick 1: grab item (cooldown = 3)
    step_factory(&mut app);

    // Ticks 2-4: cooldown counting down (3 -> 2 -> 1 -> 0)
    step_factory(&mut app);
    step_factory(&mut app);
    step_factory(&mut app);

    let inv = app
        .world_mut()
        .query::<&Inventory>()
        .get(app.world(), target)
        .unwrap();
    assert_eq!(
        inv.slots.get(&ItemId(1)).copied().unwrap_or(0),
        0,
        "Item should not have arrived yet (cooldown = 3)"
    );

    // Tick 5: cooldown reaches 0, place item
    step_factory(&mut app);

    let inv = app
        .world_mut()
        .query::<&Inventory>()
        .get(app.world(), target)
        .unwrap();
    assert_eq!(
        inv.slots.get(&ItemId(1)).copied().unwrap_or(0),
        1,
        "Item should have arrived after cooldown expired"
    );
}
