//! Integration tests for broadcast deduplication and restart semantics in Scratch 3.0:
//! 1. When multiple identical broadcasts are fired in the same tick, their receiver
//!    threads coalesce so only one thread runs from the top of the block.
//! 2. When a broadcast is received by a sprite currently executing that hat,
//!    the running thread is stopped and restarted from the top of the block.

use bevy::input::ButtonInput;
use bevy::prelude::*;
use scratch_boring::{
    despawn_pending_clones, play_queued_sounds, run_greenflag_and_report_json, run_pending_threads,
    setup_scratch_project, spawn_pending_clones, stage_var_value, sync_transforms_from_positions,
    ProjectPath, Vars,
};
use std::sync::Arc;

#[test]
fn multiple_broadcasts_in_same_tick_coalesce_to_single_execution() {
    let path: Arc<str> = Arc::from("assets/broadcast_dedup.json");

    // In headless run_script:
    let count = run_greenflag_and_report_json(path.clone(), Arc::from("count"));
    let done = run_greenflag_and_report_json(path.clone(), Arc::from("done"));

    assert_eq!(done.as_ref(), "true", "broadcasting script should finish");
    assert_eq!(
        count.as_ref(),
        "1",
        "multiple non-waiting broadcasts to the same hat in the same tick should coalesce to a single receiver run (Scratch 3.0 deduplication)"
    );
}

#[test]
fn broadcast_dedup_in_bevy_ecs() {
    let path: Arc<str> = Arc::from("assets/broadcast_dedup.json");
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_plugins((AssetPlugin::default(), ImagePlugin::default()))
        .insert_resource(ButtonInput::<KeyCode>::default())
        .insert_resource(ButtonInput::<MouseButton>::default())
        .insert_resource(ProjectPath { path: path.clone() })
        .add_systems(Startup, setup_scratch_project)
        .add_systems(
            Update,
            (
                run_pending_threads,
                play_queued_sounds,
                spawn_pending_clones,
                despawn_pending_clones,
                sync_transforms_from_positions,
            )
                .chain(),
        );

    // Tick 1: Startup ran green flag hats. Sprite1 fired 3 broadcasts to "ping".
    app.update();

    // Tick 2: run_pending_threads drains spawned broadcasts and executes Sprite2's receiver.
    app.update();

    let vars = app.world().resource::<Vars>().clone();
    assert_eq!(
        stage_var_value(path.clone(), &vars, Arc::from("count")).as_ref(),
        "1",
        "Bevy run_pending_threads should deduplicate concurrent broadcasts on the same hat"
    );
    assert_eq!(
        stage_var_value(path.clone(), &vars, Arc::from("done")).as_ref(),
        "true",
        "Sprite1 should have marked done = true"
    );
}
