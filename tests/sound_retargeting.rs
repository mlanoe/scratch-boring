//! End-to-end test for dynamic retargeting of already-playing sounds:
//! when a target's volume, pitch effect, or pan effect changes while a sound
//! is currently playing, `sync_playing_sounds` and `sync_spatial_playing_sounds`
//! dynamically update the live `PlaybackSettings` and `Transform` components
//! each tick to reflect the new target state.

use bevy::audio::AudioPlugin;
use bevy::input::ButtonInput;
use bevy::prelude::*;
use scratch_boring::{
    play_queued_sounds, run_pending_threads, setup_scratch_project, sync_keyboard_state,
    sync_mouse_state, sync_playing_sounds, sync_spatial_playing_sounds, PlayingSound,
    ProjectPath, SoundQueue,
};
use std::sync::Arc;

#[test]
fn volume_and_pitch_are_dynamically_retargeted_on_playing_sound() {
    let path: Arc<str> = Arc::from("assets/sound_volume_test.sb3");
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_plugins((AssetPlugin::default(), ImagePlugin::default(), AudioPlugin::default()))
        .insert_resource(ButtonInput::<KeyCode>::default())
        .insert_resource(ButtonInput::<MouseButton>::default())
        .insert_resource(ProjectPath { path })
        .add_systems(Startup, setup_scratch_project)
        .add_systems(
            Update,
            (
                sync_keyboard_state,
                sync_mouse_state,
                run_pending_threads,
                play_queued_sounds,
                sync_playing_sounds,
            )
                .chain(),
        );

    // Tick 1: Green flag runs, sets initial volume, queues sound, play_queued_sounds spawns entity.
    app.update();

    {
        let world = app.world_mut();
        let mut query = world.query::<(&PlayingSound, &PlaybackSettings)>();
        let (playing, settings) = query
            .iter(world)
            .next()
            .expect("should have spawned a PlayingSound entity");
        assert_eq!(playing.target_id.as_ref(), "Sprite1");
        let initial_linear = settings.volume.to_linear();
        assert!((initial_linear - 1.0).abs() < 0.001, "initial volume should be 1.0");
        assert!((settings.speed - 1.0).abs() < 0.001, "initial speed should be 1.0");
    }

    // Now dynamically change volume to 40% and pitch to 120 (1 octave up, speed 2.0) on Sprite1.
    {
        let mut sound_queue = app.world_mut().resource_mut::<SoundQueue>();
        sound_queue.set_volume("Sprite1".into(), 40.0);
        sound_queue.set_pitch("Sprite1".into(), 120.0);
    }

    // Tick 2: sync_playing_sounds should retarget the already-playing entity.
    app.update();

    {
        let world = app.world_mut();
        let mut query = world.query::<(&PlayingSound, &PlaybackSettings)>();
        let (_, settings) = query
            .iter(world)
            .next()
            .expect("sound should still be playing");
        let retargeted_linear = settings.volume.to_linear();
        assert!(
            (retargeted_linear - 0.4).abs() < 0.001,
            "volume should be dynamically retargeted to 0.4, got {retargeted_linear}"
        );
        assert!(
            (settings.speed - 2.0).abs() < 0.001,
            "speed should be dynamically retargeted to 2.0, got {}",
            settings.speed
        );
    }
}

#[test]
fn pan_is_dynamically_retargeted_on_playing_spatial_sound() {
    let path: Arc<str> = Arc::from("assets/sound_pan_test.sb3");
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_plugins((AssetPlugin::default(), ImagePlugin::default(), AudioPlugin::default()))
        .insert_resource(ButtonInput::<KeyCode>::default())
        .insert_resource(ButtonInput::<MouseButton>::default())
        .insert_resource(ProjectPath { path })
        .add_systems(Startup, setup_scratch_project)
        .add_systems(
            Update,
            (
                sync_keyboard_state,
                sync_mouse_state,
                run_pending_threads,
                play_queued_sounds,
                sync_spatial_playing_sounds,
            )
                .chain(),
        );

    // Tick 1: Green flag sets pan to 100 (full right -> offset 0.9).
    app.update();

    {
        let world = app.world_mut();
        let mut query = world.query::<(&PlayingSound, &PlaybackSettings, &Transform)>();
        let (playing, settings, transform) = query
            .iter(world)
            .next()
            .expect("should have spawned a spatial PlayingSound entity");
        assert_eq!(playing.target_id.as_ref(), "Sprite1");
        assert!(settings.spatial);
        assert!(
            (transform.translation.x - 0.9).abs() < 0.001,
            "initial pan 100 should map to x = 0.9"
        );
    }

    // Now dynamically change pan to -50 (half left -> offset -0.45) on Sprite1.
    {
        let mut sound_queue = app.world_mut().resource_mut::<SoundQueue>();
        sound_queue.set_pan("Sprite1".into(), -50.0);
    }

    // Tick 2: sync_spatial_playing_sounds should retarget the already-playing entity.
    app.update();

    {
        let world = app.world_mut();
        let mut query = world.query::<(&PlayingSound, &Transform)>();
        let (_, transform) = query
            .iter(world)
            .next()
            .expect("sound should still be playing");
        assert!(
            (transform.translation.x - (-0.45)).abs() < 0.001,
            "pan should be dynamically retargeted to -0.45, got {}",
            transform.translation.x
        );
    }
}
