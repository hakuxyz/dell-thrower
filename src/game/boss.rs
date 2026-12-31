use crate::assets::AssetManager;
use crate::audio::AudioManager;
use crate::game::progression::Progression;
use crate::game::throwing::ThrowingGameplay;
use crate::physics::{spawn_impact_particles, Particle};
use crate::settings::Settings;
use crate::ui::{draw_rectangle_rounded, draw_rectangle_rounded_lines, UiManager};
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum BossType {
    BiosGuardian,
    UpdateLoop,
    DependencyHydra,
    BlueScreen,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum BossPhase {
    Intro,
    Phase1,
    Phase2,
    Phase3,
    Defeated,
    Victory,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum AttackPattern {
    ThermalThrottling,
    FanBurst,
    FirmwareLock,
    BlueScreen,
    BootLoop,
    KernelPanic,
}

pub struct BossFight {
    boss_type: BossType,
    phase: BossPhase,
    health: f32,
    max_health: f32,
    boss_position: Vec2,
    boss_size: Vec2,
    attack_timer: f32,
    animation_timer: f32,
    current_attack: Option<AttackPattern>,
    attack_phase: f32,
    projectiles: Vec<BossProjectile>,
    particles: Vec<Particle>,
    screen_shake: f32,
    screen_shake_timer: f32,
    intro_timer: f32,
    victory_timer: f32,
    telegraph_timer: f32,
    showing_telegraph: bool,
    telegraph_text: String,
    telegraph_color: Color,
    return_to_menu: bool,
    defeat_animation: f32,
    phase_transition: f32,
    arena_glitch: f32,
}

#[derive(Clone, Debug)]
struct BossProjectile {
    position: Vec2,
    velocity: Vec2,
    size: f32,
    color: Color,
    damage: f32,
    lifetime: f32,
    projectile_type: BossProjectileType,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum BossProjectileType {
    Fireball,
    Shockwave,
    FirmwareLock,
    BlueScreenFragment,
    KernelPanicWave,
}

impl BossFight {
    pub fn new() -> Self {
        Self {
            boss_type: BossType::BiosGuardian,
            phase: BossPhase::Intro,
            health: 0.0,
            max_health: 0.0,
            boss_position: Vec2::new(screen_width() - 300.0, 300.0),
            boss_size: Vec2::new(200.0, 300.0),
            attack_timer: 0.0,
            animation_timer: 0.0,
            current_attack: None,
            attack_phase: 0.0,
            projectiles: Vec::new(),
            particles: Vec::new(),
            screen_shake: 0.0,
            screen_shake_timer: 0.0,
            intro_timer: 0.0,
            victory_timer: 0.0,
            telegraph_timer: 0.0,
            showing_telegraph: false,
            telegraph_text: String::new(),
            telegraph_color: Color::new(1.0, 1.0, 1.0, 1.0),
            return_to_menu: false,
            defeat_animation: 0.0,
            phase_transition: 0.0,
            arena_glitch: 0.0,
        }
    }

    pub fn init_boss(&mut self, boss_type: BossType) {
        self.boss_type = boss_type;
        self.phase = BossPhase::Intro;
        self.health = self.max_health_for_type(boss_type);
        self.max_health = self.health;
        self.boss_position = Vec2::new(screen_width() - 300.0, 300.0);
        self.attack_timer = 0.0;
        self.animation_timer = 0.0;
        self.current_attack = None;
        self.projectiles.clear();
        self.particles.clear();
        self.intro_timer = 0.0;
        self.victory_timer = 0.0;
        self.telegraph_timer = 0.0;
        self.showing_telegraph = false;
        self.defeat_animation = 0.0;
        self.phase_transition = 0.0;
        self.arena_glitch = 0.0;
    }

    pub fn init_boss_rush(&mut self) {
        self.init_boss(BossType::BiosGuardian);
    }

    fn max_health_for_type(&self, boss_type: BossType) -> f32 {
        match boss_type {
            BossType::BiosGuardian => 1000.0,
            BossType::UpdateLoop => 1500.0,
            BossType::DependencyHydra => 2000.0,
            BossType::BlueScreen => 1200.0,
        }
    }

    pub fn update(
        &mut self,
        dt: f32,
        throwing: &mut ThrowingGameplay,
        progression: &mut Progression,
        audio: &mut AudioManager,
        settings: &Settings,
    ) {
        if self.screen_shake_timer > 0.0 {
            self.screen_shake_timer -= dt;
            self.screen_shake = self.screen_shake_timer * 15.0;
        } else {
            self.screen_shake = 0.0;
        }

        match self.phase {
            BossPhase::Intro => self.update_intro(dt, audio),
            BossPhase::Phase1 => self.update_phase1(dt, throwing, progression, audio, settings),
            BossPhase::Phase2 => self.update_phase2(dt, throwing, progression, audio, settings),
            BossPhase::Phase3 => self.update_phase3(dt, throwing, progression, audio, settings),
            BossPhase::Defeated => self.update_defeated(dt, audio, progression),
            BossPhase::Victory => self.update_victory(dt, settings),
        }

        self.update_boss_projectiles(dt, throwing);
        self.update_particles(dt);
        self.check_projectile_collisions(throwing, progression, audio);
    }

    fn update_intro(&mut self, dt: f32, audio: &mut AudioManager) {
        self.intro_timer += dt;
        self.boss_position.x =
            (screen_width() - 300.0) + (1.0 - self.intro_timer / 3.0).max(0.0) * 500.0;

        if self.intro_timer > 3.0 {
            self.phase = BossPhase::Phase1;
            self.attack_timer = 2.0;
            self.show_telegraph(
                "THERMAL THROTTLING IMMINENT",
                Color::new(1.0, 0.5, 0.0, 1.0),
                2.0,
            );
            audio.play_sound("boss_roar");
        }
    }

    fn update_phase1(
        &mut self,
        dt: f32,
        throwing: &mut ThrowingGameplay,
        _progression: &mut Progression,
        audio: &mut AudioManager,
        _settings: &Settings,
    ) {
        self.attack_timer -= dt;
        self.update_telegraph(dt);

        if self.attack_timer <= 0.0 {
            self.execute_attack(AttackPattern::ThermalThrottling, throwing, audio);
            self.attack_timer = rand::gen_range(4.0, 6.0);
            self.choose_next_attack();
        }

        if self.health <= self.max_health * 0.65 {
            self.transition_to_phase2(audio);
        }
    }

    fn update_phase2(
        &mut self,
        dt: f32,
        throwing: &mut ThrowingGameplay,
        _progression: &mut Progression,
        audio: &mut AudioManager,
        _settings: &Settings,
    ) {
        self.attack_timer -= dt;
        self.update_telegraph(dt);
        self.arena_glitch = (self.arena_glitch + dt * 0.1).min(0.3);

        if self.attack_timer <= 0.0 {
            let attack = match rand::gen_range(0, 3) {
                0 => AttackPattern::FanBurst,
                1 => AttackPattern::FirmwareLock,
                _ => AttackPattern::ThermalThrottling,
            };
            self.execute_attack(attack, throwing, audio);
            self.attack_timer = rand::gen_range(3.0, 5.0);
            self.choose_next_attack();
        }

        if self.health <= self.max_health * 0.3 {
            self.transition_to_phase3(audio);
        }
    }

    fn update_phase3(
        &mut self,
        dt: f32,
        throwing: &mut ThrowingGameplay,
        _progression: &mut Progression,
        audio: &mut AudioManager,
        _settings: &Settings,
    ) {
        self.attack_timer -= dt;
        self.update_telegraph(dt);
        self.arena_glitch = (self.arena_glitch + dt * 0.15).min(0.6);

        if self.attack_timer <= 0.0 {
            let attack = match rand::gen_range(0, 4) {
                0 => AttackPattern::BlueScreen,
                1 => AttackPattern::BootLoop,
                2 => AttackPattern::KernelPanic,
                _ => AttackPattern::FanBurst,
            };
            self.execute_attack(attack, throwing, audio);
            self.attack_timer = rand::gen_range(2.5, 4.0);
            self.choose_next_attack();
        }

        if self.health <= 0.0 {
            self.phase = BossPhase::Defeated;
            self.defeat_animation = 0.0;
            audio.play_sound("victory");
        }
    }

    fn transition_to_phase2(&mut self, audio: &mut AudioManager) {
        self.phase = BossPhase::Phase2;
        self.phase_transition = 1.0;
        self.show_telegraph(
            "PHASE 2: FIRMWARE LOCKDOWN",
            Color::new(1.0, 0.0, 0.3, 1.0),
            3.0,
        );
        audio.play_sound("boss_roar");
    }

    fn transition_to_phase3(&mut self, audio: &mut AudioManager) {
        self.phase = BossPhase::Phase3;
        self.phase_transition = 1.0;
        self.show_telegraph("PHASE 3: KERNEL PANIC", Color::new(1.0, 0.0, 0.0, 1.0), 3.0);
        audio.play_sound("boss_roar");
    }

    fn choose_next_attack(&mut self) {
        self.current_attack = Some(match rand::gen_range(0, 3) {
            0 => AttackPattern::ThermalThrottling,
            1 => AttackPattern::FanBurst,
            _ => AttackPattern::FirmwareLock,
        });
    }

    fn execute_attack(
        &mut self,
        attack: AttackPattern,
        _throwing: &mut ThrowingGameplay,
        audio: &mut AudioManager,
    ) {
        match attack {
            AttackPattern::ThermalThrottling => {
                self.spawn_thermal_attack();
                audio.play_sound("fan_spin");
            }
            AttackPattern::FanBurst => {
                self.spawn_fan_burst();
                audio.play_sound("fan_spin");
            }
            AttackPattern::FirmwareLock => {
                self.spawn_firmware_locks();
                audio.play_sound("error_beep");
            }
            AttackPattern::BlueScreen => {
                self.spawn_blue_screen();
                audio.play_sound("error_beep");
            }
            AttackPattern::BootLoop => {
                self.spawn_boot_loop();
                audio.play_sound("fan_spin");
            }
            AttackPattern::KernelPanic => {
                self.spawn_kernel_panic();
                audio.play_sound("boss_roar");
            }
        }
    }

    fn spawn_thermal_attack(&mut self) {
        for i in 0..5 {
            let angle = (i as f32 / 5.0) * std::f32::consts::TAU;
            let velocity = Vec2::new(angle.cos(), angle.sin()) * 200.0;
            self.projectiles.push(BossProjectile {
                position: self.boss_position + Vec2::new(100.0, 150.0),
                velocity,
                size: 20.0,
                color: Color::new(1.0, 0.4, 0.0, 1.0),
                damage: 15.0,
                lifetime: 4.0,
                projectile_type: BossProjectileType::Fireball,
            });
        }
    }

    fn spawn_fan_burst(&mut self) {
        for i in 0..12 {
            let angle = (i as f32 / 12.0) * std::f32::consts::TAU;
            let velocity = Vec2::new(angle.cos(), angle.sin()) * 400.0;
            self.projectiles.push(BossProjectile {
                position: self.boss_position + Vec2::new(100.0, 150.0),
                velocity,
                size: 15.0,
                color: Color::new(0.8, 0.8, 0.9, 1.0),
                damage: 10.0,
                lifetime: 2.0,
                projectile_type: BossProjectileType::Shockwave,
            });
        }
    }

    fn spawn_firmware_locks(&mut self) {
        for _ in 0..3 {
            let x = rand::gen_range(100.0, screen_width() - 100.0);
            self.projectiles.push(BossProjectile {
                position: Vec2::new(x, -50.0),
                velocity: Vec2::new(0.0, 150.0),
                size: 60.0,
                color: Color::new(0.2, 0.2, 0.8, 0.8),
                damage: 25.0,
                lifetime: 5.0,
                projectile_type: BossProjectileType::FirmwareLock,
            });
        }
    }

    fn spawn_blue_screen(&mut self) {
        for _i in 0..20 {
            let x = rand::gen_range(0.0, screen_width());
            self.projectiles.push(BossProjectile {
                position: Vec2::new(x, -20.0),
                velocity: Vec2::new(rand::gen_range(-50.0, 50.0), 300.0),
                size: rand::gen_range(10.0, 30.0),
                color: Color::new(0.0, 0.3, 1.0, 0.9),
                damage: 20.0,
                lifetime: 3.0,
                projectile_type: BossProjectileType::BlueScreenFragment,
            });
        }
    }

    fn spawn_boot_loop(&mut self) {
        for i in 0..8 {
            let angle = (i as f32 / 8.0) * std::f32::consts::TAU;
            let velocity = Vec2::new(angle.cos(), angle.sin()) * 300.0;
            self.projectiles.push(BossProjectile {
                position: self.boss_position + Vec2::new(100.0, 150.0),
                velocity,
                size: 25.0,
                color: Color::new(1.0, 0.8, 0.0, 1.0),
                damage: 15.0,
                lifetime: 4.0,
                projectile_type: BossProjectileType::Fireball,
            });
        }
        self.attack_timer = 1.0;
    }

    fn spawn_kernel_panic(&mut self) {
        let wave_count = 3;
        for w in 0..wave_count {
            let _delay = w as f32 * 0.5;
            for i in 0..10 {
                let x = i as f32 * screen_width() / 10.0;
                self.projectiles.push(BossProjectile {
                    position: Vec2::new(x, screen_height() + 50.0),
                    velocity: Vec2::new(0.0, -500.0),
                    size: screen_width() / 10.0,
                    color: Color::new(1.0, 0.0, 0.2, 0.7),
                    damage: 30.0,
                    lifetime: 2.0,
                    projectile_type: BossProjectileType::KernelPanicWave,
                });
            }
        }
    }

    fn update_boss_projectiles(&mut self, dt: f32, _throwing: &mut ThrowingGameplay) {
        for proj in &mut self.projectiles {
            proj.position += proj.velocity * dt;
            proj.lifetime -= dt;

            match proj.projectile_type {
                BossProjectileType::Fireball => {
                    proj.velocity.y += 100.0 * dt;
                }
                BossProjectileType::Shockwave => {
                    proj.velocity *= 0.98;
                }
                BossProjectileType::FirmwareLock => {
                    proj.velocity.y += 50.0 * dt;
                }
                BossProjectileType::BlueScreenFragment => {
                    proj.velocity.y += 200.0 * dt;
                    proj.velocity.x *= 0.99;
                }
                BossProjectileType::KernelPanicWave => {
                    proj.velocity.y *= 0.95;
                }
            }
        }

        self.projectiles.retain(|p| {
            p.lifetime > 0.0 && p.position.y < screen_height() + 100.0 && p.position.y > -100.0
        });
    }

    fn check_projectile_collisions(
        &mut self,
        throwing: &mut ThrowingGameplay,
        progression: &mut Progression,
        audio: &mut AudioManager,
    ) {
        if let Some(player_proj) = &throwing.projectile {
            let player_rect = player_proj.bounds();

            for i in 0..self.projectiles.len() {
                let (bx, by, size) = {
                    let boss_proj = &self.projectiles[i];
                    (boss_proj.position.x, boss_proj.position.y, boss_proj.size)
                };
                let boss_rect = Rect::new(bx - size / 2.0, by - size / 2.0, size, size);

                if player_rect.overlaps(&boss_rect) && player_proj.bouncing {
                    let pos = self.projectiles[i].position;
                    self.take_damage(25.0, audio, progression);
                    self.projectiles[i].lifetime = 0.0;
                    self.spawn_hit_particles(pos);
                }
            }

            let boss_rect = Rect::new(
                self.boss_position.x,
                self.boss_position.y,
                self.boss_size.x,
                self.boss_size.y,
            );
            if player_rect.overlaps(&boss_rect) && player_proj.bouncing {
                self.take_damage(50.0, audio, progression);
                self.spawn_hit_particles(Vec2::new(
                    self.boss_position.x + 100.0,
                    self.boss_position.y + 150.0,
                ));
            }
        }
    }

    fn take_damage(
        &mut self,
        damage: f32,
        audio: &mut AudioManager,
        progression: &mut Progression,
    ) {
        self.health = (self.health - damage).max(0.0);
        progression.save_data.record_damage(damage as f64);
        audio.play_sound_with_volume("boss_hit", 0.7);
        self.trigger_screen_shake(0.4);
    }

    fn spawn_hit_particles(&mut self, position: Vec2) {
        let parts =
            spawn_impact_particles(position, Vec2::ZERO, Color::new(1.0, 0.8, 0.2, 1.0), 15);
        self.particles.extend(parts);
    }

    fn update_particles(&mut self, dt: f32) {
        for particle in &mut self.particles {
            particle.update(dt, 980.0);
        }
        self.particles.retain(|p| p.is_alive());
    }

    fn update_telegraph(&mut self, dt: f32) {
        if self.showing_telegraph {
            self.telegraph_timer -= dt;
            if self.telegraph_timer <= 0.0 {
                self.showing_telegraph = false;
            }
        }
    }

    fn show_telegraph(&mut self, text: &str, color: Color, duration: f32) {
        self.telegraph_text = text.to_string();
        self.telegraph_color = color;
        self.telegraph_timer = duration;
        self.showing_telegraph = true;
    }

    fn update_defeated(
        &mut self,
        dt: f32,
        _audio: &mut AudioManager,
        progression: &mut Progression,
    ) {
        self.defeat_animation += dt;
        self.boss_position.y += dt * 50.0;
        self.boss_position.x += (self.defeat_animation * 5.0).sin() * 5.0;

        if self.defeat_animation > 0.5 && self.defeat_animation - dt <= 0.5 {
            progression.save_data.record_boss_defeated(self.boss_type);
        }

        if self.defeat_animation > 3.0 {
            self.phase = BossPhase::Victory;
            self.victory_timer = 0.0;
        }
    }

    fn update_victory(&mut self, dt: f32, settings: &Settings) {
        self.victory_timer += dt;
        if self.victory_timer > 5.0 || settings.controls.throw_key.pressed() {
            self.return_to_menu = true;
        }
    }

    pub fn should_return(&self) -> bool {
        self.return_to_menu
    }

    pub fn draw(&self, assets: &AssetManager, ui: &UiManager, _throwing: &ThrowingGameplay) {
        let _shake_offset = ui.get_screen_shake_offset();

        self.draw_arena(assets, ui);
        self.draw_boss(assets, ui);
        self.draw_boss_projectiles(ui);
        self.draw_particles(ui);
        self.draw_health_bar(ui);
        self.draw_telegraph(ui);

        if self.phase == BossPhase::Victory {
            self.draw_victory(ui);
        }
    }

    fn draw_arena(&self, _assets: &AssetManager, _ui: &UiManager) {
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(0.05, 0.02, 0.03, 1.0),
        );

        for i in 0..20 {
            let x = (i as f32 * 80.0 + self.animation_timer * 50.0) % screen_width();
            let y = screen_height() - 50.0;
            draw_rectangle(x, y, 60.0, 50.0, Color::new(0.1, 0.05, 0.08, 1.0));
        }

        let glitch_intensity = self.arena_glitch;
        if glitch_intensity > 0.0 {
            for _ in 0..(glitch_intensity * 20.0) as u32 {
                let x = rand::gen_range(0.0, screen_width());
                let y = rand::gen_range(0.0, screen_height());
                let w = rand::gen_range(10.0, 100.0);
                let h = rand::gen_range(2.0, 10.0);
                let color = Color::new(1.0, 0.0, 0.2, glitch_intensity * 0.3);
                draw_rectangle(x, y, w, h, color);
            }
        }
    }

    fn draw_boss(&self, _assets: &AssetManager, ui: &UiManager) {
        let alpha = if self.phase == BossPhase::Defeated {
            1.0 - self.defeat_animation / 3.0
        } else {
            1.0
        };
        let _color = Color::new(1.0, 1.0, 1.0, alpha);

        let pulse = (self.animation_timer * 3.0).sin() * 0.05 + 1.0;
        let size = self.boss_size * pulse;

        draw_rectangle_rounded(
            Rect::new(self.boss_position.x, self.boss_position.y, size.x, size.y),
            0.1,
            12,
            Color::new(0.15, 0.05, 0.1, alpha),
        );
        draw_rectangle_rounded_lines(
            Rect::new(self.boss_position.x, self.boss_position.y, size.x, size.y),
            0.1,
            12,
            3.0,
            Color::new(1.0, 0.2, 0.3, alpha),
        );

        let eye_y = self.boss_position.y + 80.0;
        let eye_size = 30.0 * pulse;
        draw_circle(
            self.boss_position.x + 60.0,
            eye_y,
            eye_size,
            Color::new(1.0, 0.0, 0.2, alpha),
        );
        draw_circle(
            self.boss_position.x + 140.0,
            eye_y,
            eye_size,
            Color::new(1.0, 0.0, 0.2, alpha),
        );

        let core_y = self.boss_position.y + 200.0;
        let core_pulse = (self.animation_timer * 5.0).sin() * 0.2 + 0.8;
        draw_circle(
            self.boss_position.x + 100.0,
            core_y,
            40.0 * core_pulse,
            Color::new(1.0, 0.3, 0.0, alpha * core_pulse),
        );
        draw_circle(
            self.boss_position.x + 100.0,
            core_y,
            20.0 * core_pulse,
            Color::new(1.0, 0.8, 0.2, alpha * core_pulse),
        );

        let name = "BIOS GUARDIAN";
        let name_dims = measure_text(name, Some(&ui.font_bold), 24, 1.0);
        draw_text_ex(
            name,
            self.boss_position.x + 100.0 - name_dims.width / 2.0,
            self.boss_position.y - 20.0,
            TextParams {
                font: Some(&ui.font_bold),
                font_size: 24,
                color: Color::new(1.0, 0.2, 0.3, alpha),
                ..Default::default()
            },
        );
    }

    fn draw_boss_projectiles(&self, ui: &UiManager) {
        for proj in &self.projectiles {
            let alpha = (proj.lifetime / 4.0).min(1.0);
            let color = Color::new(
                proj.color.r,
                proj.color.g,
                proj.color.b,
                proj.color.a * alpha,
            );

            match proj.projectile_type {
                BossProjectileType::Fireball => {
                    draw_circle(proj.position.x, proj.position.y, proj.size, color);
                    draw_circle(
                        proj.position.x,
                        proj.position.y,
                        proj.size * 0.5,
                        Color::new(1.0, 0.8, 0.2, alpha),
                    );
                }
                BossProjectileType::Shockwave => {
                    draw_circle_lines(proj.position.x, proj.position.y, proj.size, 2.0, color);
                }
                BossProjectileType::FirmwareLock => {
                    draw_rectangle_rounded(
                        Rect::new(
                            proj.position.x - proj.size / 2.0,
                            proj.position.y - proj.size / 2.0,
                            proj.size,
                            proj.size,
                        ),
                        0.2,
                        8,
                        color,
                    );
                    let lock_text = "🔒";
                    let dims = measure_text(lock_text, Some(&ui.font_regular), 20, 1.0);
                    draw_text_ex(
                        lock_text,
                        proj.position.x - dims.width / 2.0,
                        proj.position.y + dims.height / 2.0,
                        TextParams {
                            font: Some(&ui.font_regular),
                            font_size: 20,
                            color: Color::new(1.0, 1.0, 1.0, 1.0),
                            ..Default::default()
                        },
                    );
                }
                BossProjectileType::BlueScreenFragment => {
                    draw_rectangle(
                        proj.position.x - proj.size / 2.0,
                        proj.position.y - proj.size / 2.0,
                        proj.size,
                        proj.size,
                        color,
                    );
                }
                BossProjectileType::KernelPanicWave => {
                    draw_rectangle(
                        proj.position.x - proj.size / 2.0,
                        proj.position.y - proj.size / 2.0,
                        proj.size,
                        proj.size,
                        color,
                    );
                }
            }
        }
    }

    fn draw_particles(&self, _ui: &UiManager) {
        for particle in &self.particles {
            particle.draw();
        }
    }

    fn draw_health_bar(&self, ui: &UiManager) {
        let bar_w = 600.0;
        let bar_h = 30.0;
        let x = screen_width() / 2.0 - bar_w / 2.0;
        let y = 50.0;

        draw_rectangle_rounded(Rect::new(x, y, bar_w, bar_h), 0.5, 8, ui.theme.surface);
        draw_rectangle_rounded_lines(Rect::new(x, y, bar_w, bar_h), 0.5, 8, 2.0, ui.theme.border);

        let health_pct = self.health / self.max_health;
        let health_color = if health_pct > 0.5 {
            ui.theme.error
        } else if health_pct > 0.25 {
            ui.theme.warning
        } else {
            Color::new(1.0, 0.0, 0.0, 1.0)
        };
        draw_rectangle_rounded(
            Rect::new(x, y, bar_w * health_pct, bar_h),
            0.5,
            8,
            health_color,
        );

        let phase_text = match self.phase {
            BossPhase::Phase1 => "PHASE 1",
            BossPhase::Phase2 => "PHASE 2",
            BossPhase::Phase3 => "PHASE 3",
            _ => "",
        };
        if !phase_text.is_empty() {
            let _phase_dims = measure_text(phase_text, ui.font("bold"), 16, 1.0);
            draw_text_ex(
                phase_text,
                x + bar_w + 20.0,
                y + bar_h / 2.0 + 6.0,
                TextParams {
                    font: ui.font("bold"),
                    font_size: 16,
                    color: ui.theme.primary,
                    ..Default::default()
                },
            );
        }
    }

    fn draw_telegraph(&self, ui: &UiManager) {
        if self.showing_telegraph {
            let alpha = (self.telegraph_timer / 2.0).min(1.0);
            let dims = measure_text(&self.telegraph_text, ui.font("bold"), 32, 1.0);
            let x = screen_width() / 2.0 - dims.width / 2.0;
            let y = screen_height() / 2.0 - 100.0;

            draw_rectangle_rounded(
                Rect::new(x - 20.0, y - 20.0, dims.width + 40.0, dims.height + 40.0),
                0.2,
                12,
                Color::new(0.0, 0.0, 0.0, 0.8 * alpha),
            );
            draw_rectangle_rounded_lines(
                Rect::new(x - 20.0, y - 20.0, dims.width + 40.0, dims.height + 40.0),
                0.2,
                12,
                2.0,
                Color::new(
                    self.telegraph_color.r,
                    self.telegraph_color.g,
                    self.telegraph_color.b,
                    alpha,
                ),
            );

            draw_text_ex(
                &self.telegraph_text,
                x,
                y + dims.height,
                TextParams {
                    font: ui.font("bold"),
                    font_size: 32,
                    color: Color::new(
                        self.telegraph_color.r,
                        self.telegraph_color.g,
                        self.telegraph_color.b,
                        alpha,
                    ),
                    ..Default::default()
                },
            );
        }
    }

    fn draw_victory(&self, ui: &UiManager) {
        let overlay_alpha = (self.victory_timer / 2.0).min(1.0);
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(0.0, 0.1, 0.05, overlay_alpha),
        );

        let text = "BIOS GUARDIAN DEFEATED";
        let dims = measure_text(text, ui.font("bold"), 48, 1.0);
        let alpha = overlay_alpha;
        draw_text_ex(
            text,
            screen_width() / 2.0 - dims.width / 2.0,
            screen_height() / 2.0 - 50.0,
            TextParams {
                font: ui.font("bold"),
                font_size: 48,
                color: Color::new(
                    ui.theme.success.r,
                    ui.theme.success.g,
                    ui.theme.success.b,
                    alpha,
                ),
                ..Default::default()
            },
        );

        let text2 = "HaliadeSYS installation secured.";
        let dims2 = measure_text(text2, ui.font("regular"), 24, 1.0);
        draw_text_ex(
            text2,
            screen_width() / 2.0 - dims2.width / 2.0,
            screen_height() / 2.0 + 20.0,
            TextParams {
                font: ui.font("regular"),
                font_size: 24,
                color: Color::new(
                    ui.theme.text_primary.r,
                    ui.theme.text_primary.g,
                    ui.theme.text_primary.b,
                    alpha,
                ),
                ..Default::default()
            },
        );

        let text3 = "Press any key to continue...";
        let dims3 = measure_text(text3, ui.font("regular"), 18, 1.0);
        let pulse_alpha = ((self.victory_timer * 3.0).sin() * 0.5 + 0.5) * alpha;
        draw_text_ex(
            text3,
            screen_width() / 2.0 - dims3.width / 2.0,
            screen_height() / 2.0 + 80.0,
            TextParams {
                font: ui.font("regular"),
                font_size: 18,
                color: Color::new(
                    ui.theme.text_secondary.r,
                    ui.theme.text_secondary.g,
                    ui.theme.text_secondary.b,
                    pulse_alpha,
                ),
                ..Default::default()
            },
        );
    }

    fn trigger_screen_shake(&mut self, intensity: f32) {
        self.screen_shake_timer = intensity.max(self.screen_shake_timer);
    }

    pub fn cleanup(&mut self) {
        self.projectiles.clear();
        self.particles.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_boss() -> BossFight {
        BossFight {
            boss_type: BossType::BiosGuardian,
            phase: BossPhase::Defeated,
            health: 100.0,
            max_health: 100.0,
            boss_position: Vec2::new(900.0, 300.0),
            boss_size: Vec2::new(200.0, 300.0),
            attack_timer: 0.0,
            animation_timer: 0.0,
            current_attack: None,
            attack_phase: 0.0,
            projectiles: Vec::new(),
            particles: Vec::new(),
            screen_shake: 0.0,
            screen_shake_timer: 0.0,
            intro_timer: 0.0,
            victory_timer: 0.0,
            telegraph_timer: 0.0,
            showing_telegraph: false,
            telegraph_text: String::new(),
            telegraph_color: Color::new(1.0, 1.0, 1.0, 1.0),
            return_to_menu: false,
            defeat_animation: 0.0,
            phase_transition: 0.0,
            arena_glitch: 0.0,
        }
    }

    #[test]
    fn boss_health_per_type() {
        let boss = test_boss();
        assert_eq!(boss.max_health_for_type(BossType::BiosGuardian), 1000.0);
        assert_eq!(boss.max_health_for_type(BossType::UpdateLoop), 1500.0);
        assert_eq!(boss.max_health_for_type(BossType::DependencyHydra), 2000.0);
        assert_eq!(boss.max_health_for_type(BossType::BlueScreen), 1200.0);
    }

    #[test]
    fn damage_clamps_at_zero() {
        let mut boss = test_boss();
        let mut audio = crate::audio::AudioManager::silent_for_tests();
        let mut prog = Progression::new();
        boss.take_damage(40.0, &mut audio, &mut prog);
        assert_eq!(boss.health, 60.0);
        assert_eq!(prog.save_data.statistics.damage_dealt, 40.0);
        boss.take_damage(999.0, &mut audio, &mut prog);
        assert_eq!(boss.health, 0.0);
    }

    #[test]
    fn defeated_transitions_to_victory_and_records_kill() {
        let mut boss = test_boss();
        let mut audio = crate::audio::AudioManager::silent_for_tests();
        let mut prog = Progression::new();

        boss.update_defeated(0.6, &mut audio, &mut prog);
        assert_eq!(boss.phase, BossPhase::Defeated);
        assert_eq!(prog.save_data.statistics.bosses_defeated, 1);

        boss.update_defeated(3.0, &mut audio, &mut prog);
        assert_eq!(boss.phase, BossPhase::Victory);
    }
}
