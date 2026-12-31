use crate::assets::AssetManager;
use crate::audio::AudioManager;
use crate::game::progression::Progression;
use crate::physics::{
    calculate_throw_result, spawn_bolt_particles, spawn_impact_particles, Particle, PhysicsConfig,
    ProjectileState,
};
use crate::settings::Settings;
use crate::ui::{draw_rectangle_rounded, draw_rectangle_rounded_lines, Button, UiManager};
use macroquad::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThrowPhase {
    Aiming,
    Charging,
    Throwing,
    Flying,
    Landed,
    Result,
}

pub struct ThrowingGameplay {
    pub phase: ThrowPhase,
    pub projectile: Option<ProjectileState>,
    config: PhysicsConfig,
    charge: f32,
    charge_time: f32,
    aim_angle: f32,
    ground_y: f32,
    start_pos: Vec2,
    particles: Vec<Particle>,
    camera_offset: Vec2,
    screen_shake: f32,
    screen_shake_timer: f32,
    throw_count: u32,
    combo: u32,
    last_throw_result: Option<crate::physics::ThrowResult>,
    show_result_timer: f32,
    return_to_menu: bool,
    paused: bool,
    pause_button: Button,
    upgrade_notification: Option<(String, f32)>,
}

impl ThrowingGameplay {
    pub fn new() -> Self {
        let ground_y = 550.0;
        let start_pos = Vec2::new(150.0, ground_y - 50.0);

        let pause_button = Button::new(Rect::new(screen_width() - 60.0, 20.0, 40.0, 40.0), "||")
            .icon("⏸".to_string())
            .ghost();

        Self {
            phase: ThrowPhase::Aiming,
            projectile: None,
            config: PhysicsConfig::default(),
            charge: 0.0,
            charge_time: 0.0,
            aim_angle: -0.7,
            ground_y,
            start_pos,
            particles: Vec::new(),
            camera_offset: Vec2::ZERO,
            screen_shake: 0.0,
            screen_shake_timer: 0.0,
            throw_count: 0,
            combo: 0,
            last_throw_result: None,
            show_result_timer: 0.0,
            return_to_menu: false,
            paused: false,
            pause_button,
            upgrade_notification: None,
        }
    }

    pub fn reset_for_story(&mut self) {
        self.phase = ThrowPhase::Aiming;
        self.projectile = None;
        self.charge = 0.0;
        self.charge_time = 0.0;
        self.particles.clear();
        self.camera_offset = Vec2::ZERO;
        self.screen_shake = 0.0;
        self.throw_count = 0;
        self.combo = 0;
        self.return_to_menu = false;
        self.paused = false;
    }

    pub fn reset_for_endless(&mut self) {
        self.reset_for_story();
        self.combo = 0;
    }

    pub fn update(
        &mut self,
        dt: f32,
        progression: &mut Progression,
        audio: &mut AudioManager,
        settings: &Settings,
    ) {
        if self.paused {
            self.pause_button.rect = Rect::new(screen_width() - 60.0, 20.0, 40.0, 40.0);
            if self
                .pause_button
                .update(dt, Vec2::new(mouse_position().0, mouse_position().1))
            {
                self.paused = false;
            }
            return;
        }

        self.pause_button.rect = Rect::new(screen_width() - 60.0, 20.0, 40.0, 40.0);

        if self.screen_shake_timer > 0.0 {
            self.screen_shake_timer -= dt;
            self.screen_shake = self.screen_shake_timer * 12.0;
        } else {
            self.screen_shake = 0.0;
        }

        if let Some((_, timer)) = &mut self.upgrade_notification {
            *timer -= dt;
            if *timer <= 0.0 {
                self.upgrade_notification = None;
            }
        }

        match self.phase {
            ThrowPhase::Aiming => self.update_aiming(dt, settings, audio),
            ThrowPhase::Charging => self.update_charging(dt, audio, settings),
            ThrowPhase::Throwing => self.update_throwing(dt, audio),
            ThrowPhase::Flying => self.update_flying(dt, progression, audio, settings),
            ThrowPhase::Landed => self.update_landed(dt, progression, audio),
            ThrowPhase::Result => self.update_result(dt, settings),
        }

        self.update_particles(dt);
        self.update_camera(dt);
    }

    fn update_aiming(&mut self, _dt: f32, settings: &Settings, audio: &mut AudioManager) {
        let mouse = mouse_position();
        let dx = mouse.0 - self.start_pos.x;
        let dy = mouse.1 - self.start_pos.y;
        self.aim_angle = dy.atan2(dx).clamp(-1.4, -0.1);

        if settings.controls.throw_key.down() {
            self.phase = ThrowPhase::Charging;
            self.charge_time = 0.0;
            audio.play_sound("menu_select");
        }

        if settings.controls.pause_key.pressed() || settings.controls.menu_key.pressed() {
            self.paused = true;
        }
    }

    fn update_charging(&mut self, dt: f32, _audio: &mut AudioManager, settings: &Settings) {
        self.charge_time += dt * self.config.charge_rate;
        self.charge = (self.charge_time / self.config.max_charge_time).min(1.0);

        let mouse = mouse_position();
        let dx = mouse.0 - self.start_pos.x;
        let dy = mouse.1 - self.start_pos.y;
        self.aim_angle = dy.atan2(dx).clamp(-1.4, -0.1);

        if settings.controls.throw_key.released() {
            self.phase = ThrowPhase::Throwing;
        }

        if self.charge_time >= self.config.max_charge_time {
            self.phase = ThrowPhase::Throwing;
        }
    }

    fn update_throwing(&mut self, _dt: f32, audio: &mut AudioManager) {
        let force = self.config.min_throw_force
            + (self.config.max_throw_force - self.config.min_throw_force) * self.charge;
        let mass = 2.5;
        let width = 64.0;
        let height = 40.0;

        self.projectile = Some(ProjectileState::new(
            self.start_pos,
            self.aim_angle,
            force,
            mass,
            width,
            height,
        ));
        self.phase = ThrowPhase::Flying;
        self.throw_count += 1;
        self.charge = 0.0;
        self.charge_time = 0.0;

        audio.play_sound_with_volume("throw", 0.8);
        self.trigger_screen_shake(0.3);
    }

    fn update_flying(
        &mut self,
        dt: f32,
        _progression: &mut Progression,
        audio: &mut AudioManager,
        _settings: &Settings,
    ) {
        let mut bounce_started = false;
        if let Some(proj) = &mut self.projectile {
            let prev_bouncing = proj.bouncing;
            proj.update(dt, &self.config, self.ground_y);

            if proj.bouncing && !prev_bouncing {
                audio.play_sound_with_volume("bounce", 0.6);
                let parts = spawn_impact_particles(
                    proj.position,
                    proj.velocity,
                    Color::new(0.8, 0.6, 0.3, 1.0),
                    8,
                );
                self.particles.extend(parts);
                bounce_started = true;
            }

            if !proj.is_moving() && !proj.bouncing {
                self.phase = ThrowPhase::Landed;
            }

            self.camera_offset.x = (proj.position.x - 300.0).max(0.0);
        }
        if bounce_started {
            self.trigger_screen_shake(0.15);
        }
    }

    fn update_landed(&mut self, _dt: f32, progression: &mut Progression, audio: &mut AudioManager) {
        if let Some(proj) = self.projectile {
            let charge_ratio = self.charge_time / self.config.max_charge_time;
            let result = calculate_throw_result(&proj, &self.config, charge_ratio);

            let mut bolts_earned = result.score;
            let mut score_multiplier = 1.0;

            if result.critical {
                bolts_earned = (bolts_earned as f32 * 2.0) as u64;
                score_multiplier *= 2.0;
                audio.play_sound("success_chime");
                self.trigger_screen_shake(0.5);
                self.upgrade_notification = Some(("CRITICAL IMPACT!".to_string(), 2.0));
            }

            if result.perfect {
                bolts_earned = (bolts_earned as f32 * 1.5) as u64;
                score_multiplier *= 1.5;
                self.upgrade_notification = Some(("PERFECT THROW!".to_string(), 2.0));
            }

            self.combo += 1;
            let combo_bonus = (self.combo as f32 * 0.1).min(2.0);
            bolts_earned = (bolts_earned as f32 * (1.0 + combo_bonus)) as u64;

            progression.add_currency(bolts_earned);
            progression.record_throw(proj.total_distance, bolts_earned, self.combo, "standard");

            if result.critical {
                progression.record_critical();
            }
            if result.perfect {
                progression.record_perfect_throw();
            }

            audio.play_sound_with_volume("coin", 0.5);
            self.trigger_screen_shake(0.2);

            let bolt_parts =
                spawn_bolt_particles(proj.position, 12, Color::new(1.0, 0.85, 0.2, 1.0));
            self.particles.extend(bolt_parts);

            self.last_throw_result = Some(result);
            self.show_result_timer = 3.0;
            self.phase = ThrowPhase::Result;
        }
    }

    fn update_result(&mut self, dt: f32, settings: &Settings) {
        self.show_result_timer -= dt;
        if self.show_result_timer <= 0.0 || settings.controls.throw_key.pressed() {
            self.phase = ThrowPhase::Aiming;
            self.projectile = None;
            self.camera_offset = Vec2::ZERO;
            self.last_throw_result = None;
        }
    }

    fn update_particles(&mut self, dt: f32) {
        self.particles.retain_mut(|p| {
            p.update(dt, self.config.gravity);
            p.is_alive()
        });
    }

    fn update_camera(&mut self, dt: f32) {
        let target_x = self.camera_offset.x;
        self.camera_offset.x += (target_x - self.camera_offset.x) * dt * 5.0;
    }

    pub fn draw(&self, assets: &AssetManager, ui: &UiManager, progression: &Progression) {
        let _shake_offset = ui.get_screen_shake_offset();

        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            ui.theme.background,
        );

        self.draw_background(assets, ui);
        self.draw_ground(ui);
        self.draw_particles();

        if let Some(proj) = &self.projectile {
            self.draw_projectile(assets, proj);
        }

        self.draw_aim_line(ui);
        self.draw_charge_meter(ui);
        self.draw_hud(ui, progression);

        if let Some(result) = &self.last_throw_result {
            self.draw_result(ui, result);
        }

        if let Some((text, timer)) = &self.upgrade_notification {
            self.draw_notification(ui, text, *timer);
        }

        self.pause_button.draw(&ui.theme, ui.font("bold"), 16.0);
    }

    fn draw_background(&self, assets: &AssetManager, _ui: &UiManager) {
        if let Some(bg) = assets.get("background_gameplay") {
            let scale = screen_height() / bg.height();
            let offset_x = -(self.camera_offset.x * 0.3) % (bg.width() * scale);
            for i in -1..=2 {
                draw_texture_ex(
                    bg,
                    offset_x + i as f32 * bg.width() * scale,
                    0.0,
                    Color::new(0.4, 0.4, 0.45, 1.0),
                    DrawTextureParams {
                        dest_size: Some(Vec2::new(bg.width() * scale, screen_height())),
                        ..Default::default()
                    },
                );
            }
        }
    }

    fn draw_ground(&self, ui: &UiManager) {
        let ground_rect = Rect::new(
            -self.camera_offset.x,
            self.ground_y,
            screen_width() + self.camera_offset.x * 2.0,
            screen_height() - self.ground_y,
        );
        draw_rectangle(
            ground_rect.x,
            ground_rect.y,
            ground_rect.w,
            ground_rect.h,
            ui.theme.surface,
        );

        for i in 0..20 {
            let x = -self.camera_offset.x + i as f32 * 80.0;
            let y = self.ground_y + (rand::gen_range(0.0, 1.0) * 10.0) as f32;
            draw_circle(
                x,
                y,
                rand::gen_range(1.0, 3.0),
                Color::new(0.3, 0.3, 0.35, 1.0),
            );
        }

        draw_line(
            -self.camera_offset.x,
            self.ground_y,
            screen_width() - self.camera_offset.x,
            self.ground_y,
            3.0,
            ui.theme.border,
        );
    }

    fn draw_projectile(&self, assets: &AssetManager, proj: &ProjectileState) {
        let screen_pos = Vec2::new(proj.position.x - self.camera_offset.x, proj.position.y);
        assets.draw_dell(
            "main",
            screen_pos,
            proj.rotation,
            1.0,
            Color::new(1.0, 1.0, 1.0, 1.0),
        );
    }

    fn draw_aim_line(&self, ui: &UiManager) {
        if self.phase == ThrowPhase::Aiming || self.phase == ThrowPhase::Charging {
            let len = 150.0 + self.charge * 200.0;
            let end = Vec2::new(
                self.start_pos.x + self.aim_angle.cos() * len - self.camera_offset.x,
                self.start_pos.y + self.aim_angle.sin() * len,
            );

            let segments = 20;
            for i in 0..segments {
                let t = i as f32 / segments as f32;
                let next_t = (i + 1) as f32 / segments as f32;
                let start = Vec2::new(
                    self.start_pos.x + self.aim_angle.cos() * len * t - self.camera_offset.x,
                    self.start_pos.y + self.aim_angle.sin() * len * t,
                );
                let next = Vec2::new(
                    self.start_pos.x + self.aim_angle.cos() * len * next_t - self.camera_offset.x,
                    self.start_pos.y + self.aim_angle.sin() * len * next_t,
                );

                let alpha = 1.0 - t * 0.7;
                let color = Color::new(
                    ui.theme.primary.r,
                    ui.theme.primary.g,
                    ui.theme.primary.b,
                    alpha * 0.6,
                );
                draw_line(start.x, start.y, next.x, next.y, 3.0 - t * 2.0, color);
            }

            draw_circle(end.x, end.y, 6.0, ui.theme.primary);
        }
    }

    fn draw_charge_meter(&self, ui: &UiManager) {
        if self.phase == ThrowPhase::Charging {
            let meter_w = 200.0;
            let meter_h = 20.0;
            let x = self.start_pos.x - meter_w / 2.0 - self.camera_offset.x;
            let y = self.start_pos.y - 60.0;

            draw_rectangle_rounded(Rect::new(x, y, meter_w, meter_h), 0.5, 8, ui.theme.surface);
            draw_rectangle_rounded_lines(
                Rect::new(x, y, meter_w, meter_h),
                0.5,
                8,
                2.0,
                ui.theme.border,
            );

            let fill_w = meter_w * self.charge;
            let fill_color = if self.charge > 0.95 {
                ui.theme.warning
            } else {
                ui.theme.primary
            };
            draw_rectangle_rounded(Rect::new(x, y, fill_w, meter_h), 0.5, 8, fill_color);

            let label = if self.charge > 0.95 {
                "MAX POWER!"
            } else {
                "CHARGING..."
            };
            let label_dims = measure_text(label, ui.font("bold"), 14, 1.0);
            draw_text_ex(
                label,
                x + meter_w / 2.0 - label_dims.width / 2.0,
                y + meter_h / 2.0 + 5.0,
                TextParams {
                    font: ui.font("bold"),
                    font_size: 14,
                    color: ui.theme.text_primary,
                    ..Default::default()
                },
            );
        }
    }

    fn draw_hud(&self, ui: &UiManager, progression: &Progression) {
        let padding = 20.0;
        let y = 20.0;

        let throws_text = format!("THROWS: {}", self.throw_count);
        draw_text_ex(
            &throws_text,
            padding,
            y + 24.0,
            TextParams {
                font: ui.font("bold"),
                font_size: 18,
                color: ui.theme.text_primary,
                ..Default::default()
            },
        );

        let bolts_text = format!("BOLTS: {}", progression.currency());
        let bolts_dims = measure_text(&bolts_text, ui.font("bold"), 18, 1.0);
        draw_text_ex(
            &bolts_text,
            screen_width() - padding - bolts_dims.width,
            y + 24.0,
            TextParams {
                font: ui.font("bold"),
                font_size: 18,
                color: ui.theme.primary,
                ..Default::default()
            },
        );

        if self.combo > 1 {
            let combo_text = format!("COMBO x{}", self.combo);
            let combo_dims = measure_text(&combo_text, ui.font("bold"), 24, 1.0);
            draw_text_ex(
                &combo_text,
                screen_width() / 2.0 - combo_dims.width / 2.0,
                y + 30.0,
                TextParams {
                    font: ui.font("bold"),
                    font_size: 24,
                    color: ui.theme.warning,
                    ..Default::default()
                },
            );
        }

        let distance_text = if let Some(proj) = &self.projectile {
            format!("DIST: {:.1}m", proj.total_distance / 10.0)
        } else {
            "DIST: 0.0m".to_string()
        };
        draw_text_ex(
            &distance_text,
            padding,
            y + 50.0,
            TextParams {
                font: ui.font("regular"),
                font_size: 14,
                color: ui.theme.text_secondary,
                ..Default::default()
            },
        );
    }

    fn draw_result(&self, ui: &UiManager, result: &crate::physics::ThrowResult) {
        let panel_w = 400.0;
        let panel_h = 280.0;
        let x = screen_width() / 2.0 - panel_w / 2.0;
        let y = screen_height() / 2.0 - panel_h / 2.0;

        draw_rectangle_rounded(
            Rect::new(x, y, panel_w, panel_h),
            0.05,
            16,
            ui.theme.surface,
        );
        draw_rectangle_rounded_lines(
            Rect::new(x, y, panel_w, panel_h),
            0.05,
            16,
            2.0,
            ui.theme.primary,
        );

        let title = if result.perfect {
            "PERFECT THROW!"
        } else if result.critical {
            "CRITICAL IMPACT!"
        } else {
            "THROW RESULT"
        };
        let title_color = if result.perfect {
            ui.theme.warning
        } else if result.critical {
            ui.theme.error
        } else {
            ui.theme.primary
        };
        let title_dims = measure_text(title, ui.font("bold"), 28, 1.0);
        draw_text_ex(
            title,
            x + panel_w / 2.0 - title_dims.width / 2.0,
            y + 50.0,
            TextParams {
                font: ui.font("bold"),
                font_size: 28,
                color: title_color,
                ..Default::default()
            },
        );

        let stats = [
            (
                format!("Distance: {:.1}m", result.distance / 10.0),
                ui.theme.text_primary,
            ),
            (format!("Score: {}", result.score), ui.theme.primary),
            (
                format!("Bounces: {}", result.bounces),
                ui.theme.text_secondary,
            ),
            (
                format!("Max Height: {:.1}m", result.max_height / 10.0),
                ui.theme.text_secondary,
            ),
            (
                format!("Combo: x{:.1}", result.combo_multiplier),
                ui.theme.warning,
            ),
        ];

        for (i, (text, color)) in stats.iter().enumerate() {
            let ty = y + 90.0 + i as f32 * 35.0;
            let dims = measure_text(text, ui.font("regular"), 18, 1.0);
            draw_text_ex(
                text,
                x + panel_w / 2.0 - dims.width / 2.0,
                ty,
                TextParams {
                    font: ui.font("regular"),
                    font_size: 18,
                    color: *color,
                    ..Default::default()
                },
            );
        }

        let hint = "Click or press SPACE to throw again";
        let hint_dims = measure_text(hint, ui.font("regular"), 14, 1.0);
        draw_text_ex(
            hint,
            x + panel_w / 2.0 - hint_dims.width / 2.0,
            y + panel_h - 30.0,
            TextParams {
                font: ui.font("regular"),
                font_size: 14,
                color: ui.theme.text_disabled,
                ..Default::default()
            },
        );
    }

    fn draw_notification(&self, ui: &UiManager, text: &str, timer: f32) {
        let alpha = (timer / 2.0).min(1.0);
        let dims = measure_text(text, ui.font("bold"), 24, 1.0);
        let x = screen_width() / 2.0 - dims.width / 2.0;
        let y = 100.0;
        draw_text_ex(
            text,
            x,
            y,
            TextParams {
                font: ui.font("bold"),
                font_size: 24,
                color: Color::new(
                    ui.theme.warning.r,
                    ui.theme.warning.g,
                    ui.theme.warning.b,
                    alpha,
                ),
                ..Default::default()
            },
        );
    }

    fn draw_particles(&self) {
        for particle in &self.particles {
            particle.draw();
        }
    }

    pub fn trigger_screen_shake(&mut self, intensity: f32) {
        self.screen_shake_timer = intensity.max(self.screen_shake_timer);
    }

    pub fn should_return_to_menu(&self) -> bool {
        self.return_to_menu
    }

    pub fn cleanup(&mut self) {
        self.particles.clear();
    }
}
