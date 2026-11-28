//! Headless proof that Boring ECS wiring actually runs the interpreter
//! end to end through a real `Update` system.

mod common;

use common::TestApp;
use scratch_boring::{
    run_pending_threads, setup_scratch_project, stage_var_value, ProjectPath, Vars,
};
use std::sync::Arc;

fn test_app() -> TestApp {
    let path: Arc<str> = Arc::from("assets/broadcasts.json");
    let mut app = TestApp::new();
    app.insert_resource(ProjectPath { path })
        .add_startup(setup_scratch_project)
        .add_update(run_pending_threads);
    app
}

#[test]
fn startup_spawns_one_sprite_per_target_and_inserts_runtime_resources() {
    let mut app = test_app();
    app.update();

    let sprite_count = app
        .world
        .queryEntities(&vec![Arc::<str>::from("ScratchSprite")], &vec![])
        .len();
    assert_eq!(sprite_count, 3, "expected one ScratchSprite entity per target");
    assert!(
        app.get_resource::<Vars>().is_some(),
        "Vars should have been inserted as a real Boring ECS resource"
    );
}

#[test]
fn update_tick_runs_the_queued_greenflag_script_via_run_pending_threads() {
    let mut app = test_app();
    app.update();

    let vars = app.resource::<Vars>();
    let path: Arc<str> = Arc::from("assets/broadcasts.json");
    let get = |name: &'static str| stage_var_value(path.clone(), &vars, Arc::from(name));

    assert_eq!(get("done").as_ref(), "true");
    assert_eq!(get("receivedC").as_ref(), "true");
    assert_eq!(get("receivedA").as_ref(), "false");
    assert_eq!(get("receivedB").as_ref(), "false");

    app.update();
    let vars = app.resource::<Vars>();
    let get = |name: &'static str| stage_var_value(path.clone(), &vars, Arc::from(name));
    assert_eq!(get("receivedA").as_ref(), "true");
    assert_eq!(get("receivedB").as_ref(), "true");
}
