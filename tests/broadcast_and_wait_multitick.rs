//! Verifies true multi-tick `event_broadcastandwait`: when a receiver yields
//! across multiple ticks (e.g. a `repeat 3` loop), the broadcasting script
//! waits across those ticks rather than continuing prematurely or abandoning
//! the receiver, and resumes only once all receivers finish.

use bevy::input::ButtonInput;
use bevy::prelude::*;
use scratch_boring::{
    despawn_pending_clones, play_queued_sounds, run_greenflag_and_report_json, run_pending_threads,
    setup_scratch_project, spawn_pending_clones, stage_var_value, sync_transforms_from_positions,
    ProjectPath, Vars,
};
use std::sync::Arc;

const FIXTURE: &str = "assets/broadcast_and_wait_multitick.json";

#[test]
fn broadcast_and_wait_waits_for_yielding_receiver_in_headless_mode() {
    let path: Arc<str> = Arc::from(FIXTURE);
    assert_eq!(run_greenflag_and_report_json(path.clone(), Arc::from("counter")).as_ref(), "3");
    assert_eq!(run_greenflag_and_report_json(path.clone(), Arc::from("observed")).as_ref(), "3");
    assert_eq!(run_greenflag_and_report_json(path.clone(), Arc::from("done")).as_ref(), "true");
}

#[test]
fn broadcast_and_wait_yields_parent_across_ticks_until_receiver_loop_finishes() {
    let path: Arc<str> = Arc::from(FIXTURE);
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

    let get = |app: &App, name: &'static str| {
        let vars = app.world().resource::<Vars>();
        stage_var_value(path.clone(), vars, Arc::from(name)).to_string()
    };

    // Tick 1: parent calls `broadcast "work" and wait`; receiver runs 1st
    // iteration (counter = 1) and yields; parent must still be waiting.
    app.update();
    assert_eq!(get(&app, "counter"), "1");
    assert_eq!(get(&app, "done"), "false", "parent must wait while receiver is mid-repeat");

    // Tick 2: receiver runs 2nd iteration (counter = 2) and yields.
    app.update();
    assert_eq!(get(&app, "counter"), "2");
    assert_eq!(get(&app, "done"), "false");

    // Run ticks until parent wakes up and completes (within a small bound).
    for _ in 0..4 {
        app.update();
        if get(&app, "done") == "true" {
            break;
        }
    }

    assert_eq!(get(&app, "counter"), "3", "receiver should complete all 3 iterations");
    assert_eq!(get(&app, "done"), "true", "parent should resume once receiver finishes");
    assert_eq!(
        get(&app, "observed"),
        "3",
        "parent reading counter immediately after broadcast-and-wait must observe 3"
    );
}
