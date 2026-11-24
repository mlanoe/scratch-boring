//! Tests `sensing_coloristouchingcolor`'s own real geometry/color-matching
//! logic (`scan_scene_for_color_touching_color`, `runtime.br`) via `run_report_
//! color_touching_color_test` (`boring/scheduler.br`), a headless entry point
//! that tests sampling of the sprite's own costume pixels against scene/stage buffers.
//!
//! Costume buffer:
//! 20x20 sprite costume where:
//! - Left half (x in 0..10): pure blue (#0000ff)
//! - Right half (x in 10..20): pure yellow (#ffff00)
//!
//! Scene buffer:
//! Opaque white everywhere (#ffffff) except a solid red square (#ff0000)
//! centered at stage (0, 0), from canvas x in [200, 280) / y in [140, 220).
//! Stage coordinates roughly [-40..40, -40..40].

use scratch_boring::run_report_color_touching_color_test;

fn build_scene_with_red_square() -> Vec<u8> {
    let mut data = vec![255u8; 480 * 360 * 4];
    for py in 140..220 {
        for px in 200..280 {
            let i = ((py * 480 + px) * 4) as usize;
            data[i] = 255;
            data[i + 1] = 0;
            data[i + 2] = 0;
            data[i + 3] = 255;
        }
    }
    data
}

fn build_two_tone_sprite_costume() -> Vec<u8> {
    let mut pixels = vec![0u8; 20 * 20 * 4];
    for y in 0..20 {
        for x in 0..20 {
            let i = ((y * 20 + x) * 4) as usize;
            if x < 10 {
                // Blue: #0000ff
                pixels[i] = 0;
                pixels[i + 1] = 0;
                pixels[i + 2] = 255;
                pixels[i + 3] = 255;
            } else {
                // Yellow: #ffff00
                pixels[i] = 255;
                pixels[i + 1] = 255;
                pixels[i + 2] = 0;
                pixels[i + 3] = 255;
            }
        }
    }
    pixels
}

#[test]
fn blue_part_of_sprite_touches_red_square() {
    let stage = build_scene_with_red_square();
    let scene = stage.clone();
    let sprite = build_two_tone_sprite_costume();

    // Sprite centered at stage x = -35.0, y = 0.0. Width = 20, height = 20.
    // Sprite spans x: [-45.0, -25.0].
    // Red square spans x: [-40.0, 40.0].
    // - Left half (blue, x: -45..-35): overlaps red square between -40 and -35,
    //   and overlaps white background between -45 and -40.
    // - Right half (yellow, x: -35..-25): entirely inside red square.
    let touches_red_with_blue = run_report_color_touching_color_test(
        scene.clone(), stage.clone(), &sprite,
        20.0, 20.0, 20.0, 20.0,
        -35.0, 0.0, 90.0,
        "don't rotate".into(),
        "#0000ff".into(),
        "#ff0000".into(),
    );
    assert!(touches_red_with_blue, "Blue half of sprite should touch red square");

    let touches_white_with_blue = run_report_color_touching_color_test(
        scene.clone(), stage.clone(), &sprite,
        20.0, 20.0, 20.0, 20.0,
        -35.0, 0.0, 90.0,
        "don't rotate".into(),
        "#0000ff".into(),
        "#ffffff".into(),
    );
    assert!(touches_white_with_blue, "Blue half of sprite should also touch white background outside red square");

    let yellow_touches_white = run_report_color_touching_color_test(
        scene.clone(), stage.clone(), &sprite,
        20.0, 20.0, 20.0, 20.0,
        -35.0, 0.0, 90.0,
        "don't rotate".into(),
        "#ffff00".into(),
        "#ffffff".into(),
    );
    assert!(!yellow_touches_white, "Yellow half of sprite is entirely inside red square, should NOT touch white");
}

#[test]
fn sprite_far_from_red_square_does_not_touch_red() {
    let stage = build_scene_with_red_square();
    let scene = stage.clone();
    let sprite = build_two_tone_sprite_costume();

    // Placed far away at stage (200, 150)
    let touches = run_report_color_touching_color_test(
        scene.clone(), stage.clone(), &sprite,
        20.0, 20.0, 20.0, 20.0,
        200.0, 150.0, 90.0,
        "don't rotate".into(),
        "#0000ff".into(),
        "#ff0000".into(),
    );
    assert!(!touches, "Sprite far away should not touch red square");

    let touches_white = run_report_color_touching_color_test(
        scene.clone(), stage.clone(), &sprite,
        20.0, 20.0, 20.0, 20.0,
        200.0, 150.0, 90.0,
        "don't rotate".into(),
        "#0000ff".into(),
        "#ffffff".into(),
    );
    assert!(touches_white, "Sprite far away should touch white background");
}

#[test]
fn non_existent_color_on_sprite_never_reports_touching() {
    let stage = build_scene_with_red_square();
    let scene = stage.clone();
    let sprite = build_two_tone_sprite_costume();

    // Asking if green (#00ff00) is touching red (#ff0000). Sprite has no green pixels!
    let touches = run_report_color_touching_color_test(
        scene.clone(), stage.clone(), &sprite,
        20.0, 20.0, 20.0, 20.0,
        -35.0, 0.0, 90.0,
        "don't rotate".into(),
        "#00ff00".into(),
        "#ff0000".into(),
    );
    assert!(!touches, "Green color is not present on sprite, should report false");
}

#[test]
fn scratch_render_tolerance_matches_slightly_off_colors() {
    let stage = build_scene_with_red_square();
    let scene = stage.clone();
    let sprite = build_two_tone_sprite_costume();

    // Query with #0000f8 (differing by low bits from #0000ff) touching #f80000 (differing by low bits from #ff0000)
    let touches = run_report_color_touching_color_test(
        scene.clone(), stage.clone(), &sprite,
        20.0, 20.0, 20.0, 20.0,
        -35.0, 0.0, 90.0,
        "don't rotate".into(),
        "#0000f8".into(),
        "#f80000".into(),
    );
    assert!(touches, "Real scratch-render tolerance should match slightly off mask and target colors");
}
