use bevy::prelude::*;
use bevy_factory::prelude::*;

fn setup_spatial_app() -> App {
    let mut app = App::new();
    app.add_plugins((
        bevy::app::ScheduleRunnerPlugin::default(),
        bevy::asset::AssetPlugin::default(),
    ));
    app.add_plugins(FactoryPlugin);
    app
}

#[test]
fn test_spatial_index_syncs_added_components() {
    let mut app = setup_spatial_app();

    let entity = app.world_mut().spawn((GridPosition::new(3, 4),)).id();
    app.world_mut().run_schedule(Update);

    let index = app.world().resource::<SpatialIndex>();
    assert_eq!(index.get(GridPosition::new(3, 4)), Some(entity));
}

#[test]
fn test_spatial_index_syncs_changed_components() {
    let mut app = setup_spatial_app();

    let entity = app.world_mut().spawn((GridPosition::new(3, 4),)).id();
    app.world_mut().run_schedule(Update);

    {
        let mut pos = app.world_mut().get_mut::<GridPosition>(entity).unwrap();
        *pos = GridPosition::new(10, 10);
    }
    app.world_mut().run_schedule(Update);

    let index = app.world().resource::<SpatialIndex>();
    assert_eq!(index.get(GridPosition::new(3, 4)), None);
    assert_eq!(index.get(GridPosition::new(10, 10)), Some(entity));
}

#[test]
fn test_spatial_index_syncs_removed_components() {
    let mut app = setup_spatial_app();

    let entity = app.world_mut().spawn((GridPosition::new(3, 4),)).id();
    app.world_mut().run_schedule(Update);

    app.world_mut().entity_mut(entity).remove::<GridPosition>();
    app.world_mut().run_schedule(Update);

    let index = app.world().resource::<SpatialIndex>();
    assert_eq!(index.get(GridPosition::new(3, 4)), None);
    assert_eq!(index.entity_count(), 0);
}

#[test]
fn test_spatial_index_with_footprint() {
    let mut app = setup_spatial_app();

    let entity = app
        .world_mut()
        .spawn((
            GridPosition::new(0, 0),
            Footprint {
                width: 2,
                height: 2,
            },
        ))
        .id();
    app.world_mut().run_schedule(Update);

    let index = app.world().resource::<SpatialIndex>();
    assert_eq!(index.get(GridPosition::new(0, 0)), Some(entity));
    assert_eq!(index.get(GridPosition::new(1, 0)), Some(entity));
    assert_eq!(index.get(GridPosition::new(0, 1)), Some(entity));
    assert_eq!(index.get(GridPosition::new(1, 1)), Some(entity));
    assert_eq!(index.cell_count(), 4);
}

#[test]
fn test_spatial_index_tracks_multiple_entities() {
    let mut app = setup_spatial_app();

    let e1 = app.world_mut().spawn((GridPosition::new(0, 0),)).id();
    let e2 = app.world_mut().spawn((GridPosition::new(1, 0),)).id();
    let e3 = app.world_mut().spawn((GridPosition::new(0, 1),)).id();
    app.world_mut().run_schedule(Update);

    let index = app.world().resource::<SpatialIndex>();
    assert_eq!(index.entity_count(), 3);
    assert_eq!(index.get(GridPosition::new(0, 0)), Some(e1));
    assert_eq!(index.get(GridPosition::new(1, 0)), Some(e2));
    assert_eq!(index.get(GridPosition::new(0, 1)), Some(e3));
}

#[test]
fn test_spatial_index_entity_movement() {
    let mut app = setup_spatial_app();

    let entity = app.world_mut().spawn((GridPosition::new(5, 5),)).id();
    app.world_mut().run_schedule(Update);

    // Move entity
    {
        let mut pos = app.world_mut().get_mut::<GridPosition>(entity).unwrap();
        *pos = GridPosition::new(6, 6);
    }
    app.world_mut().run_schedule(Update);

    let index = app.world().resource::<SpatialIndex>();
    assert_eq!(index.get(GridPosition::new(5, 5)), None);
    assert_eq!(index.get(GridPosition::new(6, 6)), Some(entity));
    assert_eq!(index.entity_count(), 1);
}

#[test]
fn test_spatial_index_occupied_detection() {
    let mut app = setup_spatial_app();

    app.world_mut().spawn((GridPosition::new(2, 2),)).id();
    app.world_mut().run_schedule(Update);

    let index = app.world().resource::<SpatialIndex>();
    assert!(index.is_occupied(GridPosition::new(2, 2), &Footprint::SINGLE));
    assert!(!index.is_occupied(GridPosition::new(3, 3), &Footprint::SINGLE));
}
