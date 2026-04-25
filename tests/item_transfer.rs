use bevy::prelude::*;
use bevy_factory::prelude::*;

fn setup_test_app() -> App {
    let mut app = App::new();

    // Minimal headless setup: just enough for schedules to run.
    app.add_plugins((
        bevy::app::ScheduleRunnerPlugin::default(),
        bevy::asset::AssetPlugin::default(),
    ));

    app.add_plugins(FactoryPlugin);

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
        app.world_mut().run_schedule(FactorySchedule);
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
        app.world_mut().run_schedule(FactorySchedule);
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
