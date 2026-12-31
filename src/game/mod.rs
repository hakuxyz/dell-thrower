pub mod boss;
pub mod garage;
pub mod installation;
pub mod menu;
pub mod modes;
pub mod progression;
pub mod throwing;

use crate::assets::AssetManager;
use crate::audio::AudioManager;
use crate::save::SaveData;
use crate::settings::Settings;
use crate::ui::*;
use macroquad::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameState {
    Splash,
    MainMenu,
    Gameplay,
    Garage,
    Upgrades,
    Achievements,
    Statistics,
    Settings,
    Credits,
    InstallationMission,
    BossFight,
    GameModeSelect,
    Sandbox,
    ThrowingRange,
    Exit,
}

pub struct Game {
    state: GameState,
    prev_state: GameState,
    settings: Settings,
    save_data: SaveData,
    audio: AudioManager,
    assets: AssetManager,
    ui: UiManager,
    menu: menu::MainMenu,
    throwing: throwing::ThrowingGameplay,
    progression: progression::Progression,
    garage: garage::Garage,
    installation: installation::InstallationMission,
    boss: boss::BossFight,
    modes: modes::GameModes,
    transition: Transition,
    show_continue: bool,
}

struct Transition {
    active: bool,
    progress: f32,
    from: GameState,
    to: GameState,
    speed: f32,
}

impl Game {
    pub async fn new() -> Self {
        let settings = Settings::load().await;
        let save_data = SaveData::load().await;
        let audio = AudioManager::new(&settings.audio).await;
        let assets = AssetManager::new().await;
        let ui = UiManager::new(&assets, &settings).await;

        let show_continue = save_data.has_progress();

        let mut game = Self {
            state: GameState::Splash,
            prev_state: GameState::Splash,
            settings,
            save_data,
            audio,
            assets,
            ui,
            menu: menu::MainMenu::new(),
            throwing: throwing::ThrowingGameplay::new(),
            progression: progression::Progression::new(),
            garage: garage::Garage::new(),
            installation: installation::InstallationMission::new(),
            boss: boss::BossFight::new(),
            modes: modes::GameModes::new(),
            transition: Transition::new(),
            show_continue,
        };

        game.apply_settings();
        game
    }

    fn apply_settings(&mut self) {
        self.audio
            .set_master_volume(self.settings.audio.master_volume);
        self.audio
            .set_music_volume(self.settings.audio.music_volume);
        self.audio.set_sfx_volume(self.settings.audio.sfx_volume);
    }

    pub async fn run(&mut self) {
        self.audio.play_music("menu");

        loop {
            let dt = get_frame_time();

            self.handle_transitions(dt);
            self.update(dt).await;
            self.draw().await;

            if self.state == GameState::Exit {
                break;
            }

            next_frame().await;
        }

        self.save_data.save().await;
        self.settings.save().await;
    }

    fn handle_transitions(&mut self, dt: f32) {
        if self.transition.active {
            self.transition.progress += dt * self.transition.speed;
            if self.transition.progress >= 1.0 {
                self.transition.progress = 1.0;
                self.transition.active = false;
                self.state = self.transition.to;
                self.on_state_enter(self.state);
            }
        }
    }

    fn change_state(&mut self, new_state: GameState) {
        if new_state == self.state {
            return;
        }
        self.prev_state = self.state;
        self.transition = Transition::new_with(self.state, new_state, 8.0);
        self.on_state_exit(self.state);
    }

    fn on_state_enter(&mut self, state: GameState) {
        match state {
            GameState::MainMenu => self.audio.play_music("menu"),
            GameState::Gameplay => self.audio.play_music("gameplay"),
            GameState::BossFight => self.audio.play_music("boss"),
            GameState::InstallationMission => self.audio.play_music("installation"),
            _ => {}
        }
    }

    fn on_state_exit(&mut self, state: GameState) {
        match state {
            GameState::Gameplay => self.throwing.cleanup(),
            GameState::BossFight => self.boss.cleanup(),
            GameState::InstallationMission => self.installation.cleanup(),
            _ => {}
        }
    }

    async fn update(&mut self, dt: f32) {
        if self.transition.active {
            return;
        }

        match self.state {
            GameState::Splash => {
                self.menu.update_splash(dt);
                if self.menu.splash_done() {
                    self.change_state(GameState::MainMenu);
                }
            }
            GameState::MainMenu => {
                self.menu.update(dt, &mut self.show_continue);
                if let Some(action) = self.menu.get_action() {
                    self.handle_menu_action(action).await;
                }
            }
            GameState::Gameplay => {
                self.throwing
                    .update(dt, &mut self.progression, &mut self.audio, &self.settings);
                if self.throwing.should_return_to_menu() {
                    self.change_state(GameState::MainMenu);
                }
            }
            GameState::Garage => {
                self.garage
                    .update(dt, &mut self.progression, &mut self.audio, &self.settings);
                if self.garage.should_return() {
                    self.change_state(GameState::MainMenu);
                }
            }
            GameState::Upgrades => {
                self.progression
                    .update_upgrades(dt, &mut self.audio, &self.settings);
                if self.progression.should_return_from_upgrades() {
                    self.change_state(GameState::Garage);
                }
            }
            GameState::Achievements => {
                self.progression.update_achievements(dt, &self.settings);
                if self.progression.should_return_from_achievements() {
                    self.change_state(GameState::MainMenu);
                }
            }
            GameState::Statistics => {
                self.progression.update_statistics(dt, &self.settings);
                if self.progression.should_return_from_statistics() {
                    self.change_state(GameState::MainMenu);
                }
            }
            GameState::Settings => {
                self.ui
                    .update_settings(dt, &mut self.settings, &mut self.audio, &mut self.assets);
                if self.ui.should_return_from_settings() {
                    self.apply_settings();
                    self.change_state(GameState::MainMenu);
                }
            }
            GameState::Credits => {
                if self.ui.update_credits(dt) {
                    self.change_state(GameState::MainMenu);
                }
            }
            GameState::InstallationMission => {
                self.installation
                    .update(dt, &mut self.audio, &mut self.save_data, &self.settings);
                if self.installation.should_transition_to_boss() {
                    self.boss.init_boss(boss::BossType::BiosGuardian);
                    self.change_state(GameState::BossFight);
                } else if self.installation.should_return() {
                    self.change_state(GameState::MainMenu);
                }
            }
            GameState::BossFight => {
                self.boss.update(
                    dt,
                    &mut self.throwing,
                    &mut self.progression,
                    &mut self.audio,
                    &self.settings,
                );
                if self.boss.should_return() {
                    self.save_data.set_installation_complete();
                    self.change_state(GameState::MainMenu);
                }
            }
            GameState::GameModeSelect => {
                self.modes.sync_unlocks(&self.save_data.unlocked_modes);
                self.modes.update(dt, &mut self.audio, &self.settings);
                if let Some(mode) = self.modes.get_selected_mode() {
                    self.start_game_mode(mode);
                } else if self.modes.should_return() {
                    self.change_state(GameState::MainMenu);
                }
            }
            GameState::Sandbox => {
                self.modes
                    .update_sandbox(dt, &mut self.throwing, &mut self.audio, &self.settings);
                if self.modes.should_return_from_sandbox() {
                    self.change_state(GameState::GameModeSelect);
                }
            }
            GameState::ThrowingRange => {
                self.modes.update_throwing_range(
                    dt,
                    &mut self.throwing,
                    &mut self.progression,
                    &mut self.audio,
                    &self.settings,
                );
                if self.modes.should_return_from_range() {
                    self.change_state(GameState::GameModeSelect);
                }
            }
            GameState::Exit => {}
        }

        self.ui.update(dt);
    }

    async fn handle_menu_action(&mut self, action: menu::MenuAction) {
        match action {
            menu::MenuAction::Play => self.change_state(GameState::GameModeSelect),
            menu::MenuAction::Continue => {
                if self.save_data.has_gameplay_progress() {
                    self.change_state(GameState::Gameplay);
                }
            }
            menu::MenuAction::GameModes => self.change_state(GameState::GameModeSelect),
            menu::MenuAction::Garage => self.change_state(GameState::Garage),
            menu::MenuAction::Upgrades => self.change_state(GameState::Upgrades),
            menu::MenuAction::Achievements => self.change_state(GameState::Achievements),
            menu::MenuAction::Statistics => self.change_state(GameState::Statistics),
            menu::MenuAction::Settings => self.change_state(GameState::Settings),
            menu::MenuAction::Credits => self.change_state(GameState::Credits),
            menu::MenuAction::InstallMission => self.change_state(GameState::InstallationMission),
            menu::MenuAction::Exit => self.state = GameState::Exit,
        }
    }

    fn start_game_mode(&mut self, mode: modes::GameMode) {
        match mode {
            modes::GameMode::Story => {
                self.throwing.reset_for_story();
                self.change_state(GameState::Gameplay);
            }
            modes::GameMode::Endless => {
                self.throwing.reset_for_endless();
                self.change_state(GameState::Gameplay);
            }
            modes::GameMode::BossRush => {
                self.boss.init_boss_rush();
                self.change_state(GameState::BossFight);
            }
            modes::GameMode::Sandbox => self.change_state(GameState::Sandbox),
            modes::GameMode::InstallationChallenge => {
                self.change_state(GameState::InstallationMission)
            }
            modes::GameMode::ThrowingRange => self.change_state(GameState::ThrowingRange),
        }
    }

    async fn draw(&mut self) {
        clear_background(self.ui.theme.background);

        match self.state {
            GameState::Splash => self.menu.draw_splash(&self.assets, &self.ui),
            GameState::MainMenu => self.menu.draw(&self.assets, &self.ui, self.show_continue),
            GameState::Gameplay => self
                .throwing
                .draw(&self.assets, &self.ui, &self.progression),
            GameState::Garage => self.garage.draw(&self.assets, &self.ui, &self.progression),
            GameState::Upgrades => self.progression.draw_upgrades(&self.assets, &self.ui),
            GameState::Achievements => self.progression.draw_achievements(&self.assets, &self.ui),
            GameState::Statistics => self.progression.draw_statistics(&self.assets, &self.ui),
            GameState::Settings => self.ui.draw_settings(&self.assets, &self.settings),
            GameState::Credits => self.ui.draw_credits(&self.assets),
            GameState::InstallationMission => self.installation.draw(&self.assets, &self.ui),
            GameState::BossFight => self.boss.draw(&self.assets, &self.ui, &self.throwing),
            GameState::GameModeSelect => self.modes.draw(&self.assets, &self.ui),
            GameState::Sandbox => self
                .modes
                .draw_sandbox(&self.assets, &self.ui, &self.throwing),
            GameState::ThrowingRange => {
                self.modes
                    .draw_throwing_range(&self.assets, &self.ui, &self.throwing)
            }
            GameState::Exit => {}
        }

        if self.transition.active {
            self.draw_transition().await;
        }

        self.ui.draw_tooltips();
    }

    async fn draw_transition(&self) {
        let t = self.transition.progress;
        let eased = 1.0 - (1.0 - t).powi(3);
        let rect_height = screen_height() * eased;
        draw_rectangle(0.0, 0.0, screen_width(), rect_height, self.ui.theme.accent);
        draw_rectangle(
            0.0,
            screen_height() - rect_height,
            screen_width(),
            rect_height,
            self.ui.theme.accent,
        );
    }
}

impl Transition {
    fn new() -> Self {
        Self {
            active: false,
            progress: 0.0,
            from: GameState::Splash,
            to: GameState::Splash,
            speed: 8.0,
        }
    }

    fn new_with(from: GameState, to: GameState, speed: f32) -> Self {
        Self {
            active: true,
            progress: 0.0,
            from,
            to,
            speed,
        }
    }
}
