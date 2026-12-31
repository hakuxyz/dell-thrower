mod assets;
mod audio;
mod game;
mod physics;
mod save;
mod settings;
mod ui;

use game::Game;

#[macroquad::main("Dell Thrower 2")]
async fn main() {
    let mut game = Game::new().await;
    game.run().await;
}
