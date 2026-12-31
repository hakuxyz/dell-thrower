mod assets;
mod audio;
mod game;
mod physics;
mod save;
mod settings;
mod ui;

use game::Game;
use macroquad::prelude::*;

// window size/fullscreen come from the saved settings when present
fn window_conf() -> Conf {
    let mut conf = Conf::default();
    conf.window_title = "Dell Thrower 2".to_string();
    conf.window_width = 1280;
    conf.window_height = 720;
    conf.window_resizable = true;
    if let Some(dir) = dirs::config_dir() {
        let path = dir.join("dell-thrower-2").join("settings.json");
        if let Ok(data) = std::fs::read_to_string(path) {
            if let Ok(s) = serde_json::from_str::<settings::Settings>(&data) {
                conf.fullscreen = s.display.fullscreen;
                if let Some((w, h)) = s.display.resolution {
                    conf.window_width = w as i32;
                    conf.window_height = h as i32;
                }
            }
        }
    }
    conf
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new().await;
    game.run().await;
}
