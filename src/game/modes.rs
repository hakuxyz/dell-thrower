use macroquad::prelude::*;

fn mouse_pos() -> Vec2 {
    Vec2::new(mouse_position().0, mouse_position().1)
}
use crate::assets::AssetManager;
use crate::audio::AudioManager;
use crate::game::progression::Progression;
use crate::game::throwing::ThrowingGameplay;
use crate::settings::Settings;
use crate::ui::{
    draw_rectangle_rounded, draw_rectangle_rounded_lines, Button, ButtonStyle, UiManager,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameMode {
    Story,
    Endless,
    BossRush,
    Sandbox,
    InstallationChallenge,
    ThrowingRange,
}

pub struct GameModes {
    selected_mode: Option<GameMode>,
    return_to_menu: bool,
    mode_buttons: Vec<ModeButton>,
    sandbox_objects: Vec<SandboxObject>,
    sandbox_spawn_timer: f32,
    throwing_range_targets: Vec<RangeTarget>,
    throwing_range_score: u32,
    throwing_range_shots: u32,
}

#[derive(Debug, Clone)]
struct ModeButton {
    mode: GameMode,
    rect: Rect,
    button: Button,
    unlocked: bool,
    description: &'static str,
    icon: &'static str,
    label: &'static str,
}

#[derive(Debug, Clone)]
struct SandboxObject {
    position: Vec2,
    velocity: Vec2,
    size: Vec2,
    rotation: f32,
    angular_velocity: f32,
    color: Color,
    object_type: SandboxObjectType,
    lifetime: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SandboxObjectType {
    Dell,
    Cube,
    Sphere,
    Platform,
    Explosive,
}

#[derive(Debug, Clone)]
struct RangeTarget {
    position: Vec2,
    size: Vec2,
    health: f32,
    max_health: f32,
    active: bool,
    points: u32,
}

impl GameModes {
    pub fn new() -> Self {
        let modes = vec![
            (
                GameMode::Story,
                "STORY MODE",
                "Progress through the Haliade installation disaster",
                "📖",
                true,
            ),
            (
                GameMode::Endless,
                "ENDLESS",
                "Throw until you can't throw no more",
                "∞",
                true,
            ),
            (
                GameMode::BossRush,
                "BOSS RUSH",
                "Face all bosses in sequence",
                "⚔️",
                false,
            ),
            (
                GameMode::Sandbox,
                "SANDBOX",
                "Free physics playground",
                "🧪",
                true,
            ),
            (
                GameMode::InstallationChallenge,
                "INSTALL CHALLENGE",
                "Speedrun the installation",
                "💿",
                false,
            ),
            (
                GameMode::ThrowingRange,
                "THROWING RANGE",
                "Practice your aim and power",
                "🎯",
                true,
            ),
        ];

        let mut mode_buttons = Vec::new();
        for (i, (mode, label, desc, icon, unlocked)) in modes.into_iter().enumerate() {
            let row = i / 2;
            let col = i % 2;
            let x = screen_width() / 2.0 - 320.0 + col as f32 * 340.0;
            let y = 200.0 + row as f32 * 180.0;
            let button = Button::new(Rect::new(x, y + 100.0, 300.0, 50.0), label);
            mode_buttons.push(ModeButton {
                mode,
                rect: Rect::new(x, y, 300.0, 160.0),
                button,
                unlocked,
                description: desc,
                icon,
                label,
            });
        }

        let throwing_range_targets = Self::create_range_targets();

        Self {
            selected_mode: None,
            return_to_menu: false,
            mode_buttons,
            sandbox_objects: Vec::new(),
            sandbox_spawn_timer: 0.0,
            throwing_range_targets,
            throwing_range_score: 0,
            throwing_range_shots: 0,
        }
    }

    fn create_range_targets() -> Vec<RangeTarget> {
        vec![
            RangeTarget {
                position: Vec2::new(400.0, 400.0),
                size: Vec2::new(60.0, 80.0),
                health: 100.0,
                max_health: 100.0,
                active: true,
                points: 100,
            },
            RangeTarget {
                position: Vec2::new(700.0, 350.0),
                size: Vec2::new(50.0, 70.0),
                health: 150.0,
                max_health: 150.0,
                active: true,
                points: 200,
            },
            RangeTarget {
                position: Vec2::new(1000.0, 420.0),
                size: Vec2::new(40.0, 60.0),
                health: 200.0,
                max_health: 200.0,
                active: true,
                points: 300,
            },
            RangeTarget {
                position: Vec2::new(1300.0, 380.0),
                size: Vec2::new(80.0, 100.0),
                health: 100.0,
                max_health: 100.0,
                active: true,
                points: 150,
            },
            RangeTarget {
                position: Vec2::new(1600.0, 410.0),
                size: Vec2::new(30.0, 50.0),
                health: 300.0,
                max_health: 300.0,
                active: true,
                points: 500,
            },
        ]
    }

    pub fn update(&mut self, dt: f32, audio: &mut AudioManager, settings: &Settings) {
        for (i, btn) in self.mode_buttons.iter_mut().enumerate() {
            // cards are laid out from the current window size, not construction size
            let row = i / 2;
            let col = i % 2;
            let x = screen_width() / 2.0 - 320.0 + col as f32 * 340.0;
            let y = 200.0 + row as f32 * 180.0;
            btn.rect = Rect::new(x, y, 300.0, 160.0);
            btn.button.rect = Rect::new(btn.rect.x, btn.rect.y + 100.0, 300.0, 50.0);
            btn.button.style = if btn.unlocked {
                ButtonStyle::Primary
            } else {
                ButtonStyle::Disabled
            };
            btn.button.enabled = btn.unlocked;
            if btn.button.update(dt, mouse_pos()) {
                self.selected_mode = Some(btn.mode);
                audio.play_sound("menu_select");
            }
        }

        if settings.controls.menu_key.pressed() {
            self.return_to_menu = true;
        }
    }

    pub fn sync_unlocks(&mut self, unlocked: &[crate::save::GameModeSave]) {
        for btn in &mut self.mode_buttons {
            btn.unlocked = unlocked.iter().any(|m| {
                matches!(
                    (btn.mode, m),
                    (GameMode::Story, crate::save::GameModeSave::Story)
                        | (GameMode::Endless, crate::save::GameModeSave::Endless)
                        | (GameMode::BossRush, crate::save::GameModeSave::BossRush)
                        | (GameMode::Sandbox, crate::save::GameModeSave::Sandbox)
                        | (
                            GameMode::InstallationChallenge,
                            crate::save::GameModeSave::InstallationChallenge
                        )
                        | (
                            GameMode::ThrowingRange,
                            crate::save::GameModeSave::ThrowingRange
                        )
                )
            });
        }
    }

    pub fn get_selected_mode(&self) -> Option<GameMode> {
        self.selected_mode
    }

    pub fn should_return(&self) -> bool {
        self.return_to_menu
    }

    pub fn update_sandbox(
        &mut self,
        dt: f32,
        throwing: &mut ThrowingGameplay,
        audio: &mut AudioManager,
        settings: &Settings,
    ) {
        throwing.update(dt, &mut Progression::new(), audio, settings);

        self.sandbox_spawn_timer += dt;
        if self.sandbox_spawn_timer > 2.0 && self.sandbox_objects.len() < 50 {
            self.spawn_random_object();
            self.sandbox_spawn_timer = 0.0;
        }

        for obj in &mut self.sandbox_objects {
            obj.velocity.y += 980.0 * dt;
            obj.velocity *= 0.99;
            obj.position += obj.velocity * dt;
            obj.rotation += obj.angular_velocity * dt;
            obj.lifetime -= dt;

            if obj.position.y > screen_height() + 100.0 {
                obj.position.y = -100.0;
                obj.velocity.y = 0.0;
            }
        }

        self.sandbox_objects.retain(|o| o.lifetime > 0.0);

        if settings.controls.menu_key.pressed() {
            self.return_to_menu = true;
        }
    }

    fn spawn_random_object(&mut self) {
        let types = [
            SandboxObjectType::Dell,
            SandboxObjectType::Cube,
            SandboxObjectType::Sphere,
        ];
        let obj_type = types[rand::gen_range(0, types.len())];
        let x = rand::gen_range(100.0, screen_width() - 100.0);
        let color = Color::new(
            rand::gen_range(0.3, 1.0),
            rand::gen_range(0.3, 1.0),
            rand::gen_range(0.3, 1.0),
            1.0,
        );

        self.sandbox_objects.push(SandboxObject {
            position: Vec2::new(x, -50.0),
            velocity: Vec2::new(rand::gen_range(-100.0, 100.0), 0.0),
            size: Vec2::new(64.0, 40.0),
            rotation: 0.0,
            angular_velocity: rand::gen_range(-2.0, 2.0),
            color,
            object_type: obj_type,
            lifetime: 30.0,
        });
    }

    pub fn should_return_from_sandbox(&self) -> bool {
        self.return_to_menu
    }

    pub fn update_throwing_range(
        &mut self,
        dt: f32,
        throwing: &mut ThrowingGameplay,
        progression: &mut Progression,
        audio: &mut AudioManager,
        settings: &Settings,
    ) {
        throwing.update(dt, progression, audio, settings);

        if let Some(proj) = &throwing.projectile {
            let proj_rect = proj.bounds();
            for target in &mut self.throwing_range_targets {
                if target.active {
                    let target_rect = Rect::new(
                        target.position.x - target.size.x / 2.0,
                        target.position.y - target.size.y / 2.0,
                        target.size.x,
                        target.size.y,
                    );
                    if proj_rect.overlaps(&target_rect) && proj.bouncing {
                        target.health -= 50.0;
                        if target.health <= 0.0 {
                            target.active = false;
                            self.throwing_range_score += target.points;
                            audio.play_sound("destroy");
                        } else {
                            audio.play_sound("impact");
                        }
                    }
                }
            }
        }

        if throwing.phase == crate::game::throwing::ThrowPhase::Aiming
            && settings.controls.throw_key.down()
        {
            self.throwing_range_shots += 1;
        }

        if is_key_pressed(KeyCode::R) {
            self.reset_range();
        }

        if settings.controls.menu_key.pressed() {
            self.return_to_menu = true;
        }
    }

    fn reset_range(&mut self) {
        self.throwing_range_targets = Self::create_range_targets();
        self.throwing_range_score = 0;
        self.throwing_range_shots = 0;
    }

    pub fn should_return_from_range(&self) -> bool {
        self.return_to_menu
    }

    pub fn draw(&self, _assets: &AssetManager, ui: &UiManager) {
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            ui.theme.background,
        );

        let title = "GAME MODES";
        let title_dims = measure_text(title, ui.font("bold"), 40, 1.0);
        draw_text_ex(
            title,
            screen_width() / 2.0 - title_dims.width / 2.0,
            80.0,
            TextParams {
                font: ui.font("bold"),
                font_size: 40,
                color: ui.theme.primary,
                ..Default::default()
            },
        );

        for btn in &self.mode_buttons {
            let bg_color = if btn.unlocked {
                ui.theme.surface
            } else {
                Color::new(0.08, 0.08, 0.1, 1.0)
            };
            let border_color = if btn.unlocked {
                ui.theme.border
            } else {
                Color::new(0.15, 0.15, 0.18, 1.0)
            };

            draw_rectangle_rounded(btn.rect, 0.1, 16, bg_color);
            draw_rectangle_rounded_lines(btn.rect, 0.1, 16, 2.0, border_color);

            let icon_dims = measure_text(btn.icon, ui.font("regular"), 48, 1.0);
            let icon_color = if btn.unlocked {
                ui.theme.primary
            } else {
                ui.theme.text_disabled
            };
            draw_text_ex(
                btn.icon,
                btn.rect.center().x - icon_dims.width / 2.0,
                btn.rect.y + 70.0,
                TextParams {
                    font: ui.font("regular"),
                    font_size: 48,
                    color: icon_color,
                    ..Default::default()
                },
            );

            let label_dims = measure_text(btn.label, ui.font("bold"), 18, 1.0);
            let label_color = if btn.unlocked {
                ui.theme.text_primary
            } else {
                ui.theme.text_disabled
            };
            draw_text_ex(
                btn.label,
                btn.rect.center().x - label_dims.width / 2.0,
                btn.rect.y + 115.0,
                TextParams {
                    font: ui.font("bold"),
                    font_size: 18,
                    color: label_color,
                    ..Default::default()
                },
            );

            let desc_dims = measure_text(btn.description, ui.font("regular"), 12, 1.0);
            let desc_color = if btn.unlocked {
                ui.theme.text_secondary
            } else {
                ui.theme.text_disabled
            };
            draw_text_ex(
                btn.description,
                btn.rect.center().x - desc_dims.width / 2.0,
                btn.rect.y + 140.0,
                TextParams {
                    font: ui.font("regular"),
                    font_size: 12,
                    color: desc_color,
                    ..Default::default()
                },
            );

            if !btn.unlocked {
                let lock_text = "🔒 LOCKED";
                let lock_dims = measure_text(lock_text, ui.font("bold"), 14, 1.0);
                draw_text_ex(
                    lock_text,
                    btn.rect.center().x - lock_dims.width / 2.0,
                    btn.rect.y + 80.0,
                    TextParams {
                        font: ui.font("bold"),
                        font_size: 14,
                        color: ui.theme.text_disabled,
                        ..Default::default()
                    },
                );
            }

            btn.button.draw(&ui.theme, ui.font("bold"), 16.0);
        }

        let hint = "Press ESC to return";
        let hint_dims = measure_text(hint, ui.font("regular"), 14, 1.0);
        draw_text_ex(
            hint,
            screen_width() / 2.0 - hint_dims.width / 2.0,
            screen_height() - 30.0,
            TextParams {
                font: ui.font("regular"),
                font_size: 14,
                color: ui.theme.text_disabled,
                ..Default::default()
            },
        );
    }

    pub fn draw_sandbox(&self, assets: &AssetManager, ui: &UiManager, throwing: &ThrowingGameplay) {
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            ui.theme.background,
        );

        for obj in &self.sandbox_objects {
            match obj.object_type {
                SandboxObjectType::Dell => {
                    assets.draw_dell("main", obj.position, obj.rotation, 1.0, obj.color);
                }
                SandboxObjectType::Cube => {
                    draw_rectangle(
                        obj.position.x - obj.size.x / 2.0,
                        obj.position.y - obj.size.y / 2.0,
                        obj.size.x,
                        obj.size.y,
                        obj.color,
                    );
                }
                SandboxObjectType::Sphere => {
                    draw_circle(obj.position.x, obj.position.y, obj.size.x / 2.0, obj.color);
                }
                SandboxObjectType::Platform => {
                    draw_rectangle(
                        obj.position.x - obj.size.x / 2.0,
                        obj.position.y - obj.size.y / 2.0,
                        obj.size.x,
                        obj.size.y,
                        Color::new(0.3, 0.3, 0.35, 1.0),
                    );
                }
                SandboxObjectType::Explosive => {
                    draw_rectangle(
                        obj.position.x - obj.size.x / 2.0,
                        obj.position.y - obj.size.y / 2.0,
                        obj.size.x,
                        obj.size.y,
                        Color::new(1.0, 0.3, 0.3, 1.0),
                    );
                    draw_text_ex(
                        "💣",
                        obj.position.x - 12.0,
                        obj.position.y + 8.0,
                        TextParams {
                            font: ui.font("regular"),
                            font_size: 24,
                            color: Color::new(1.0, 1.0, 1.0, 1.0),
                            ..Default::default()
                        },
                    );
                }
            }
        }

        throwing.draw(assets, ui, &Progression::new());

        let title = "SANDBOX MODE";
        let _title_dims = measure_text(title, ui.font("bold"), 32, 1.0);
        draw_text_ex(
            title,
            20.0,
            50.0,
            TextParams {
                font: ui.font("bold"),
                font_size: 32,
                color: ui.theme.primary,
                ..Default::default()
            },
        );

        let hint = "ESC: Menu | Click+Drag: Spawn objects | R: Reset";
        let hint_dims = measure_text(hint, ui.font("regular"), 14, 1.0);
        draw_text_ex(
            hint,
            screen_width() / 2.0 - hint_dims.width / 2.0,
            screen_height() - 30.0,
            TextParams {
                font: ui.font("regular"),
                font_size: 14,
                color: ui.theme.text_secondary,
                ..Default::default()
            },
        );
    }

    pub fn draw_throwing_range(
        &self,
        assets: &AssetManager,
        ui: &UiManager,
        throwing: &ThrowingGameplay,
    ) {
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            ui.theme.background,
        );

        for target in &self.throwing_range_targets {
            if target.active {
                let health_pct = target.health / target.max_health;
                let color = if health_pct > 0.5 {
                    ui.theme.success
                } else if health_pct > 0.25 {
                    ui.theme.warning
                } else {
                    ui.theme.error
                };

                draw_rectangle_rounded(
                    Rect::new(
                        target.position.x - target.size.x / 2.0,
                        target.position.y - target.size.y / 2.0,
                        target.size.x,
                        target.size.y,
                    ),
                    0.2,
                    12,
                    color,
                );
                draw_rectangle_rounded_lines(
                    Rect::new(
                        target.position.x - target.size.x / 2.0,
                        target.position.y - target.size.y / 2.0,
                        target.size.x,
                        target.size.y,
                    ),
                    0.2,
                    12,
                    2.0,
                    ui.theme.border,
                );

                let points_text = format!("+{}", target.points);
                let pts_dims = measure_text(&points_text, ui.font("bold"), 16, 1.0);
                draw_text_ex(
                    &points_text,
                    target.position.x - pts_dims.width / 2.0,
                    target.position.y + 5.0,
                    TextParams {
                        font: ui.font("bold"),
                        font_size: 16,
                        color: Color::new(1.0, 1.0, 1.0, 1.0),
                        ..Default::default()
                    },
                );
            } else {
                draw_text_ex(
                    "✓",
                    target.position.x - 10.0,
                    target.position.y + 10.0,
                    TextParams {
                        font: ui.font("regular"),
                        font_size: 24,
                        color: ui.theme.success,
                        ..Default::default()
                    },
                );
            }
        }

        throwing.draw(assets, ui, &Progression::new());

        let title = "THROWING RANGE";
        let _title_dims = measure_text(title, ui.font("bold"), 32, 1.0);
        draw_text_ex(
            title,
            20.0,
            50.0,
            TextParams {
                font: ui.font("bold"),
                font_size: 32,
                color: ui.theme.primary,
                ..Default::default()
            },
        );

        let score_text = format!("SCORE: {}", self.throwing_range_score);
        let score_dims = measure_text(&score_text, ui.font("bold"), 24, 1.0);
        draw_text_ex(
            &score_text,
            screen_width() - 20.0 - score_dims.width,
            50.0,
            TextParams {
                font: ui.font("bold"),
                font_size: 24,
                color: ui.theme.primary,
                ..Default::default()
            },
        );

        let shots_text = format!("SHOTS: {}", self.throwing_range_shots);
        let shots_dims = measure_text(&shots_text, ui.font("regular"), 16, 1.0);
        draw_text_ex(
            &shots_text,
            screen_width() - 20.0 - shots_dims.width,
            85.0,
            TextParams {
                font: ui.font("regular"),
                font_size: 16,
                color: ui.theme.text_secondary,
                ..Default::default()
            },
        );

        let hint = "ESC: Menu | R: Reset Targets | SPACE/LMB: Throw";
        let hint_dims = measure_text(hint, ui.font("regular"), 14, 1.0);
        draw_text_ex(
            hint,
            screen_width() / 2.0 - hint_dims.width / 2.0,
            screen_height() - 30.0,
            TextParams {
                font: ui.font("regular"),
                font_size: 14,
                color: ui.theme.text_secondary,
                ..Default::default()
            },
        );
    }
}
