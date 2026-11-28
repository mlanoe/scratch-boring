//! End-to-end test for `"any"` KEY_OPTION semantics, on both `sensing_keypressed`
//! and `event_whenkeypressed`.

mod common;

use common::TestApp;
use scratch_boring::{
    check_key_press_hats, run_pending_threads, setup_scratch_project, stage_var_value,
    sync_keyboard_state, sync_mouse_state, KeyCode, ProjectPath, Vars,
};
use std::sync::Arc;

const FIXTURE: &str = "assets/any_key.json";

fn test_app() -> TestApp {
    let path: Arc<str> = Arc::from(FIXTURE);
    let mut app = TestApp::new();
    app.insert_resource(ProjectPath { path })
        .add_startup(setup_scratch_project)
        .add_update(sync_keyboard_state)
        .add_update(sync_mouse_state)
        .add_update(check_key_press_hats)
        .add_update(run_pending_threads);
    app
}

fn var(app: &mut TestApp, name: &'static str) -> Arc<str> {
    let vars = app.resource::<Vars>();
    stage_var_value(Arc::from(FIXTURE), &vars, Arc::from(name))
}

#[test]
fn any_key_hat_and_reporter_fire_for_an_unnamed_key_like_comma() {
    let mut app = test_app();
    app.update();
    assert_ne!(var(&mut app, "anyHat").as_ref(), "true");
    assert_ne!(var(&mut app, "anyReporter").as_ref(), "true");

    app.press_key(KeyCode::Comma);
    app.update();

    assert_eq!(var(&mut app, "anyHat").as_ref(), "true");
    assert_eq!(var(&mut app, "anyReporter").as_ref(), "true");
}
