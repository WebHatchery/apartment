//! Second Story entry point: window setup, the capture harness and the frame loop.

use macroquad::prelude::*;
use macroquad_toolkit::capture;
use macroquad_toolkit::menu;
use macroquad_toolkit::settings::SettingsFeatures;

use apartment::game::Game;
use apartment::ui;

fn window_conf() -> Conf {
    capture::capture_window_conf("APARTMENT", "Second Story", 1920, 1080)
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new().await;
    menu::install(
        apartment::release_mode::save_namespace(),
        SettingsFeatures {
            fullscreen: true,
            effects: true,
            autosave: true,
            ..Default::default()
        },
    );

    // Screenshot harness: when APARTMENT_CAPTURE_PATH is set, seed a scene,
    // simulate deterministic frames, write a PNG, and exit.
    if let Some(configs) = capture::CaptureConfig::all_from_env("APARTMENT") {
        for config in configs {
            game.begin_capture_scene(&config.scene);
            capture::run_capture_once(&config, |_dt| {
                if menu::begin_frame() {
                    clear_background(ui::theme::color::BACKGROUND());
                    game.update();
                    game.draw();
                    menu::end_frame();
                }
            })
            .await;
        }
        return;
    }

    let mut analytics = macroquad_toolkit::analytics::GameAnalytics::start(
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/analytics.json")),
        env!("CARGO_PKG_VERSION"),
        true,
        option_env!("WEBHATCHERY_ANALYTICS_SOURCE"),
    )
    .await;

    loop {
        if menu::begin_frame() {
            clear_background(ui::theme::color::BACKGROUND());
            game.update();
            game.draw();
            menu::end_frame();
        }
        while let Some(event) = menu::take_event() {
            game.handle_menu(event);
        }
        analytics.update(
            matches!(&game.state, apartment::state::GameState::Gameplay(_)) && !menu::is_open(),
        );
        next_frame().await;
    }
}
