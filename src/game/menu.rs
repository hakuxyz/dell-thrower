use macroquad::prelude::*;

fn mouse_pos() -> Vec2 {
    Vec2::new(mouse_position().0, mouse_position().1)
}
use crate::assets::AssetManager;
use crate::ui::{Button, UiManager};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    Play,
    Continue,
    GameModes,
    Garage,
    Upgrades,
    Achievements,
    Statistics,
    Settings,
    Credits,
    InstallMission,
    Exit,
}

pub struct MainMenu {
    buttons: Vec<MenuButton>,
    splash_timer: f32,
    splash_phase: SplashPhase,
    logo_scale: f32,
    logo_rotation: f32,
    background_particles: Vec<BackgroundParticle>,
    title_alpha: f32,
    menu_entered: bool,
}

#[derive(Debug, Clone)]
struct MenuButton {
    action: MenuAction,
    rect: Rect,
    button: Button,
    enabled: bool,
    icon: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SplashPhase {
    FadeIn,
    Hold,
    FadeOut,
    Done,
}

#[derive(Debug, Clone)]
struct BackgroundParticle {
    position: Vec2,
    velocity: Vec2,
    size: f32,
    color: Color,
    life: f32,
    max_life: f32,
}

impl MainMenu {
    pub fn new() -> Self {
        let actions = vec![
            (MenuAction::Play, "NEW GAME", "▶", true),
            (MenuAction::Continue, "CONTINUE", "⏩", false),
            (MenuAction::GameModes, "GAME MODES", "🎮", true),
            (MenuAction::Garage, "GARAGE", "🔧", true),
            (MenuAction::Upgrades, "UPGRADES", "⬆️", true),
            (MenuAction::Achievements, "ACHIEVEMENTS", "🏆", true),
            (MenuAction::Statistics, "STATISTICS", "📊", true),
            (MenuAction::Settings, "SETTINGS", "⚙️", true),
            (MenuAction::Credits, "CREDITS", "ℹ️", true),
            (MenuAction::InstallMission, "INSTALL HALIADE", "💿", true),
            (MenuAction::Exit, "EXIT", "✕", true),
        ];

        let mut buttons = Vec::new();
        for (i, (action, label, icon, enabled)) in actions.into_iter().enumerate() {
            let y = 200.0 + i as f32 * 55.0;
            let button = Button::new(Rect::new(0.0, y, 300.0, 50.0), label).icon(icon.to_string());
            buttons.push(MenuButton {
                action,
                rect: Rect::new(0.0, y, 300.0, 50.0),
                button,
                enabled,
                icon,
            });
        }

        let mut background_particles = Vec::new();
        for _ in 0..30 {
            background_particles.push(BackgroundParticle {
                position: Vec2::new(rand::gen_range(0.0, 1280.0), rand::gen_range(0.0, 720.0)),
                velocity: Vec2::new(rand::gen_range(-20.0, 20.0), rand::gen_range(-30.0, -10.0)),
                size: rand::gen_range(2.0, 6.0),
                color: Color::new(
                    rand::gen_range(0.0, 0.7),
                    rand::gen_range(0.3, 1.0),
                    rand::gen_range(0.7, 1.0),
                    rand::gen_range(0.2, 0.6),
                ),
                life: rand::gen_range(0.0, 10.0),
                max_life: 10.0,
            });
        }

        Self {
            buttons,
            splash_timer: 0.0,
            splash_phase: SplashPhase::FadeIn,
            logo_scale: 0.5,
            logo_rotation: 0.0,
            background_particles,
            title_alpha: 0.0,
            menu_entered: false,
        }
    }

    pub fn update(&mut self, dt: f32, show_continue: &mut bool) {
        self.splash_timer += dt;

        for particle in &mut self.background_particles {
            particle.position += particle.velocity * dt;
            particle.life += dt;
            if particle.life >= particle.max_life {
                particle.position =
                    Vec2::new(rand::gen_range(0.0, screen_width()), screen_height() + 50.0);
                particle.velocity =
                    Vec2::new(rand::gen_range(-20.0, 20.0), rand::gen_range(-30.0, -10.0));
                particle.life = 0.0;
                particle.size = rand::gen_range(2.0, 6.0);
                particle.color = Color::new(
                    rand::gen_range(0.0, 0.7),
                    rand::gen_range(0.3, 1.0),
                    rand::gen_range(0.7, 1.0),
                    rand::gen_range(0.2, 0.6),
                );
            }
        }

        let center_x = screen_width() / 2.0 - 150.0;
        for (i, btn) in self.buttons.iter_mut().enumerate() {
            let y = 200.0 + i as f32 * 55.0;
            btn.rect = Rect::new(center_x, y, 300.0, 50.0);
            btn.button.rect = btn.rect;
            btn.button.enabled = btn.enabled;

            if btn.action == MenuAction::Continue {
                btn.enabled = *show_continue;
            }

            if btn.button.update(dt, mouse_pos()) && btn.enabled {
                return;
            }
        }

        if self.menu_entered {
            self.title_alpha = (self.title_alpha + dt * 3.0).min(1.0);
        }
    }

    pub fn update_splash(&mut self, dt: f32) {
        self.splash_timer += dt;

        match self.splash_phase {
            SplashPhase::FadeIn => {
                self.logo_scale = 0.5 + self.splash_timer * 0.5;
                self.logo_rotation = self.splash_timer * 0.5;
                if self.splash_timer > 1.5 {
                    self.splash_phase = SplashPhase::Hold;
                    self.splash_timer = 0.0;
                }
            }
            SplashPhase::Hold => {
                self.logo_scale = 1.0 + (self.splash_timer * 2.0).sin() * 0.02;
                self.logo_rotation = (self.splash_timer * 0.5).sin() * 0.05;
                if self.splash_timer > 2.0 {
                    self.splash_phase = SplashPhase::FadeOut;
                    self.splash_timer = 0.0;
                }
            }
            SplashPhase::FadeOut => {
                self.logo_scale = 1.0 - self.splash_timer * 0.5;
                if self.splash_timer > 1.0 {
                    self.splash_phase = SplashPhase::Done;
                }
            }
            SplashPhase::Done => {}
        }

        for particle in &mut self.background_particles {
            particle.position += particle.velocity * dt;
            particle.life += dt;
            if particle.life >= particle.max_life {
                particle.position =
                    Vec2::new(rand::gen_range(0.0, screen_width()), screen_height() + 50.0);
                particle.velocity =
                    Vec2::new(rand::gen_range(-20.0, 20.0), rand::gen_range(-30.0, -10.0));
                particle.life = 0.0;
            }
        }
    }

    pub fn splash_done(&self) -> bool {
        self.splash_phase == SplashPhase::Done
    }

    pub fn get_action(&self) -> Option<MenuAction> {
        for btn in &self.buttons {
            if btn.button.rect.contains(mouse_pos())
                && is_mouse_button_released(MouseButton::Left)
                && btn.enabled
            {
                return Some(btn.action);
            }
        }
        None
    }

    pub fn draw(&self, _assets: &AssetManager, ui: &UiManager, show_continue: bool) {
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            ui.theme.background,
        );

        self.draw_background_particles(ui);

        let title = "DELL THROWER 2";
        let title_dims = measure_text(title, ui.font("bold"), 56, 1.0);
        let title_x = screen_width() / 2.0 - title_dims.width / 2.0;
        let title_y = 100.0;

        draw_text_ex(
            title,
            title_x + 3.0,
            title_y + 3.0,
            TextParams {
                font: ui.font("bold"),
                font_size: 56,
                color: ui.theme.shadow,
                ..Default::default()
            },
        );
        draw_text_ex(
            title,
            title_x,
            title_y,
            TextParams {
                font: ui.font("bold"),
                font_size: 56,
                color: Color::new(
                    ui.theme.primary.r,
                    ui.theme.primary.g,
                    ui.theme.primary.b,
                    self.title_alpha,
                ),
                ..Default::default()
            },
        );

        let subtitle = "The Haliade Installation Disaster";
        let sub_dims = measure_text(subtitle, ui.font("regular"), 18, 1.0);
        draw_text_ex(
            subtitle,
            screen_width() / 2.0 - sub_dims.width / 2.0,
            title_y + 70.0,
            TextParams {
                font: ui.font("regular"),
                font_size: 18,
                color: Color::new(
                    ui.theme.text_secondary.r,
                    ui.theme.text_secondary.g,
                    ui.theme.text_secondary.b,
                    self.title_alpha,
                ),
                ..Default::default()
            },
        );

        for btn in &self.buttons {
            if btn.action == MenuAction::Continue && !show_continue {
                continue;
            }
            btn.button.draw(&ui.theme, ui.font("bold"), 18.0);
        }

        let version = "v0.1.0-dev";
        let ver_dims = measure_text(version, ui.font("mono"), 12, 1.0);
        draw_text_ex(
            version,
            screen_width() - ver_dims.width - 20.0,
            screen_height() - 20.0,
            TextParams {
                font: ui.font("mono"),
                font_size: 12,
                color: ui.theme.text_disabled,
                ..Default::default()
            },
        );
    }

    pub fn draw_splash(&self, assets: &AssetManager, ui: &UiManager) {
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(0.04, 0.04, 0.05, 1.0),
        );

        self.draw_background_particles(ui);

        let logo_size = 200.0 * self.logo_scale;
        assets.draw_dell(
            "main",
            Vec2::new(screen_width() / 2.0, screen_height() / 2.0),
            self.logo_rotation,
            logo_size / 200.0,
            Color::new(1.0, 1.0, 1.0, 1.0 - self.splash_timer.max(0.0)),
        );

        if self.splash_phase == SplashPhase::Hold {
            let text = "Loading HaliadeSYS...";
            let dims = measure_text(text, ui.font("regular"), 18, 1.0);
            let alpha = (self.splash_timer * 2.0).sin().abs();
            draw_text_ex(
                text,
                screen_width() / 2.0 - dims.width / 2.0,
                screen_height() / 2.0 + 150.0,
                TextParams {
                    font: ui.font("regular"),
                    font_size: 18,
                    color: Color::new(
                        ui.theme.primary.r,
                        ui.theme.primary.g,
                        ui.theme.primary.b,
                        alpha,
                    ),
                    ..Default::default()
                },
            );
        }

        let version = "v0.1.0-dev";
        let ver_dims = measure_text(version, ui.font("mono"), 12, 1.0);
        draw_text_ex(
            version,
            screen_width() - ver_dims.width - 20.0,
            screen_height() - 20.0,
            TextParams {
                font: ui.font("mono"),
                font_size: 12,
                color: ui.theme.text_disabled,
                ..Default::default()
            },
        );
    }

    fn draw_background_particles(&self, _ui: &UiManager) {
        for particle in &self.background_particles {
            let alpha = 1.0 - particle.life / particle.max_life;
            let color = Color::new(
                particle.color.r,
                particle.color.g,
                particle.color.b,
                particle.color.a * alpha,
            );
            draw_circle(
                particle.position.x,
                particle.position.y,
                particle.size * alpha,
                color,
            );
        }
    }
}
