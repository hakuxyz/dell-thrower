use macroquad::prelude::*;

fn mouse_pos() -> Vec2 {
    Vec2::new(mouse_position().0, mouse_position().1)
}
use crate::assets::AssetManager;
use crate::audio::AudioManager;
use crate::save::SaveData;
use crate::settings::Settings;
use crate::ui::{draw_rectangle_rounded, draw_rectangle_rounded_lines, Button, UiManager};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum UpgradeCategory {
    ThrowPower,
    ThrowSpeed,
    SpinControl,
    Bounce,
    CriticalImpact,
    ChargeEfficiency,
    ComboMultiplier,
    Accuracy,
    SpecialThrows,
    AutoThrower,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum AchievementCategory {
    Throwing,
    Distance,
    Score,
    Bosses,
    Collection,
    Secrets,
    Installation,
    Misc,
}

#[derive(Clone, Debug)]
pub struct Upgrade {
    pub category: UpgradeCategory,
    pub name: &'static str,
    pub description: &'static str,
    pub max_level: u32,
    pub base_cost: u64,
    pub cost_multiplier: f32,
    pub effect_per_level: f32,
    pub icon: &'static str,
}

impl Upgrade {
    pub fn all() -> Vec<Upgrade> {
        vec![
            Upgrade {
                category: UpgradeCategory::ThrowPower,
                name: "Throw Power",
                description: "Increase maximum throwing force",
                max_level: 10,
                base_cost: 100,
                cost_multiplier: 1.5,
                effect_per_level: 0.12,
                icon: "💪",
            },
            Upgrade {
                category: UpgradeCategory::ThrowSpeed,
                name: "Throw Speed",
                description: "Faster charge rate and release",
                max_level: 8,
                base_cost: 150,
                cost_multiplier: 1.6,
                effect_per_level: 0.15,
                icon: "⚡",
            },
            Upgrade {
                category: UpgradeCategory::SpinControl,
                name: "Spin Control",
                description: "Better angular velocity control",
                max_level: 6,
                base_cost: 200,
                cost_multiplier: 1.7,
                effect_per_level: 0.2,
                icon: "🔄",
            },
            Upgrade {
                category: UpgradeCategory::Bounce,
                name: "Bounce Enhancement",
                description: "Higher and more consistent bounces",
                max_level: 8,
                base_cost: 250,
                cost_multiplier: 1.5,
                effect_per_level: 0.1,
                icon: "⬆️",
            },
            Upgrade {
                category: UpgradeCategory::CriticalImpact,
                name: "Critical Impact",
                description: "Increase critical hit chance and damage",
                max_level: 5,
                base_cost: 500,
                cost_multiplier: 2.0,
                effect_per_level: 0.25,
                icon: "💥",
            },
            Upgrade {
                category: UpgradeCategory::ChargeEfficiency,
                name: "Charge Efficiency",
                description: "Get more power from less charge time",
                max_level: 6,
                base_cost: 300,
                cost_multiplier: 1.6,
                effect_per_level: 0.1,
                icon: "⚙️",
            },
            Upgrade {
                category: UpgradeCategory::ComboMultiplier,
                name: "Combo Mastery",
                description: "Higher combo score multipliers",
                max_level: 5,
                base_cost: 400,
                cost_multiplier: 1.8,
                effect_per_level: 0.15,
                icon: "🔥",
            },
            Upgrade {
                category: UpgradeCategory::Accuracy,
                name: "Precision Aim",
                description: "Tighter aim line and angle snap",
                max_level: 4,
                base_cost: 350,
                cost_multiplier: 1.7,
                effect_per_level: 0.2,
                icon: "🎯",
            },
            Upgrade {
                category: UpgradeCategory::SpecialThrows,
                name: "Special Throws",
                description: "Unlock alternative throw types",
                max_level: 3,
                base_cost: 1000,
                cost_multiplier: 2.5,
                effect_per_level: 1.0,
                icon: "✨",
            },
            Upgrade {
                category: UpgradeCategory::AutoThrower,
                name: "Auto Thrower",
                description: "Automatically throw at intervals",
                max_level: 5,
                base_cost: 800,
                cost_multiplier: 2.0,
                effect_per_level: 0.5,
                icon: "🤖",
            },
        ]
    }

    pub fn cost_at_level(&self, level: u32) -> u64 {
        (self.base_cost as f32 * self.cost_multiplier.powi(level as i32)) as u64
    }

    pub fn effect_at_level(&self, level: u32) -> f32 {
        self.effect_per_level * level as f32
    }
}

#[derive(Clone, Debug)]
pub struct Achievement {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub category: AchievementCategory,
    pub requirement: f32,
    pub reward: u64,
    pub icon: &'static str,
    pub hidden: bool,
}

impl Achievement {
    pub fn all() -> Vec<Achievement> {
        vec![
            Achievement {
                id: "first_throw",
                name: "First Flight",
                description: "Make your first throw",
                category: AchievementCategory::Throwing,
                requirement: 1.0,
                reward: 50,
                icon: "🛫",
                hidden: false,
            },
            Achievement {
                id: "throw_100",
                name: "Centurion",
                description: "Make 100 throws",
                category: AchievementCategory::Throwing,
                requirement: 100.0,
                reward: 200,
                icon: "💯",
                hidden: false,
            },
            Achievement {
                id: "throw_1000",
                name: "Throwing Machine",
                description: "Make 1000 throws",
                category: AchievementCategory::Throwing,
                requirement: 1000.0,
                reward: 1000,
                icon: "🤖",
                hidden: false,
            },
            Achievement {
                id: "distance_100",
                name: "Going Places",
                description: "Throw 100m in a single throw",
                category: AchievementCategory::Distance,
                requirement: 100.0,
                reward: 300,
                icon: "📏",
                hidden: false,
            },
            Achievement {
                id: "distance_500",
                name: "Long Haul",
                description: "Throw 500m in a single throw",
                category: AchievementCategory::Distance,
                requirement: 500.0,
                reward: 1000,
                icon: "🚀",
                hidden: false,
            },
            Achievement {
                id: "distance_1000",
                name: "Orbital",
                description: "Throw 1000m in a single throw",
                category: AchievementCategory::Distance,
                requirement: 1000.0,
                reward: 2500,
                icon: "🛰️",
                hidden: true,
            },
            Achievement {
                id: "score_10000",
                name: "High Scorer",
                description: "Score 10,000 in a single throw",
                category: AchievementCategory::Score,
                requirement: 10000.0,
                reward: 500,
                icon: "🏆",
                hidden: false,
            },
            Achievement {
                id: "score_100000",
                name: "Score Attack",
                description: "Score 100,000 in a single throw",
                category: AchievementCategory::Score,
                requirement: 100000.0,
                reward: 2000,
                icon: "💎",
                hidden: true,
            },
            Achievement {
                id: "combo_10",
                name: "Combo Starter",
                description: "Reach a 10x combo",
                category: AchievementCategory::Throwing,
                requirement: 10.0,
                reward: 300,
                icon: "🔥",
                hidden: false,
            },
            Achievement {
                id: "combo_50",
                name: "Combo Master",
                description: "Reach a 50x combo",
                category: AchievementCategory::Throwing,
                requirement: 50.0,
                reward: 1500,
                icon: "🌟",
                hidden: true,
            },
            Achievement {
                id: "critical_10",
                name: "Crit Collector",
                description: "Land 10 critical hits",
                category: AchievementCategory::Throwing,
                requirement: 10.0,
                reward: 400,
                icon: "💥",
                hidden: false,
            },
            Achievement {
                id: "perfect_5",
                name: "Perfectionist",
                description: "Land 5 perfect throws",
                category: AchievementCategory::Throwing,
                requirement: 5.0,
                reward: 1000,
                icon: "✨",
                hidden: true,
            },
            Achievement {
                id: "boss_bios",
                name: "BIOS Breaker",
                description: "Defeat the BIOS Guardian",
                category: AchievementCategory::Bosses,
                requirement: 1.0,
                reward: 5000,
                icon: "🛡️",
                hidden: false,
            },
            Achievement {
                id: "boss_rush",
                name: "Boss Rush",
                description: "Complete Boss Rush mode",
                category: AchievementCategory::Bosses,
                requirement: 1.0,
                reward: 10000,
                icon: "⚔️",
                hidden: true,
            },
            Achievement {
                id: "install_complete",
                name: "Haliade Installed",
                description: "Complete the Haliade installation",
                category: AchievementCategory::Installation,
                requirement: 1.0,
                reward: 3000,
                icon: "💿",
                hidden: false,
            },
            Achievement {
                id: "collect_all_dells",
                name: "Dell Collector",
                description: "Unlock all Dell models",
                category: AchievementCategory::Collection,
                requirement: 6.0,
                reward: 5000,
                icon: "💻",
                hidden: true,
            },
            Achievement {
                id: "max_upgrades",
                name: "Fully Loaded",
                description: "Max out all upgrades",
                category: AchievementCategory::Collection,
                requirement: 10.0,
                reward: 10000,
                icon: "⬆️",
                hidden: true,
            },
            Achievement {
                id: "secret_dell",
                name: "???",
                description: "Discover the secret Dell",
                category: AchievementCategory::Secrets,
                requirement: 1.0,
                reward: 5000,
                icon: "🔮",
                hidden: true,
            },
        ]
    }
}

pub struct Progression {
    pub currency: u64,
    pub upgrades: HashMap<UpgradeCategory, u32>,
    pub achievements: HashMap<String, AchievementProgress>,
    pub statistics: Statistics,
    pub upgrade_buttons: Vec<UpgradeButton>,
    pub achievement_list: Vec<Achievement>,
    pub show_upgrades: bool,
    pub show_achievements: bool,
    pub show_statistics: bool,
    pub scroll_offset: f32,
    pub save_data: SaveData,
}

#[derive(Clone, Debug)]
pub struct AchievementProgress {
    pub unlocked: bool,
    pub progress: f32,
    pub unlocked_at: Option<u64>,
}

#[derive(Clone, Debug)]
pub struct Statistics {
    pub total_playtime: f64,
    pub total_throws: u64,
    pub best_distance: f32,
    pub best_score: u64,
    pub highest_combo: u32,
    pub critical_hits: u64,
    pub perfect_throws: u64,
    pub bolts_collected: u64,
    pub bolts_spent: u64,
    pub bosses_defeated: u32,
    pub enemies_destroyed: u64,
    pub damage_dealt: f64,
}

#[derive(Clone, Debug)]
struct UpgradeButton {
    category: UpgradeCategory,
    rect: Rect,
    button: Button,
    maxed: bool,
}

impl Progression {
    pub fn new() -> Self {
        let upgrades = Upgrade::all();
        let mut upgrade_buttons = Vec::new();

        for (i, upgrade) in upgrades.iter().enumerate() {
            let y = 120.0 + i as f32 * 65.0;
            let button = Button::new(Rect::new(450.0, y, 180.0, 40.0), "UPGRADE");
            upgrade_buttons.push(UpgradeButton {
                category: upgrade.category,
                rect: Rect::new(50.0, y, 400.0, 55.0),
                button,
                maxed: false,
            });
        }

        let achievements = Achievement::all();
        let mut achievement_map = HashMap::new();
        for ach in &achievements {
            achievement_map.insert(
                ach.id.to_string(),
                AchievementProgress {
                    unlocked: false,
                    progress: 0.0,
                    unlocked_at: None,
                },
            );
        }

        Self {
            currency: 0,
            upgrades: HashMap::new(),
            achievements: achievement_map,
            statistics: Statistics::default(),
            upgrade_buttons,
            achievement_list: achievements,
            show_upgrades: false,
            show_achievements: false,
            show_statistics: false,
            scroll_offset: 0.0,
            save_data: SaveData::default(),
        }
    }

    pub fn currency(&self) -> u64 {
        self.currency
    }

    pub fn add_currency(&mut self, amount: u64) {
        self.currency = self.currency.saturating_add(amount);
        self.statistics.bolts_collected = self.statistics.bolts_collected.saturating_add(amount);
    }

    pub fn spend_currency(&mut self, amount: u64) -> bool {
        if self.currency >= amount {
            self.currency -= amount;
            self.statistics.bolts_spent = self.statistics.bolts_spent.saturating_add(amount);
            true
        } else {
            false
        }
    }

    pub fn get_upgrade_level(&self, category: UpgradeCategory) -> u32 {
        *self.upgrades.get(&category).unwrap_or(&0)
    }

    pub fn can_afford_upgrade(&self, category: UpgradeCategory) -> bool {
        let upgrade = Upgrade::all()
            .into_iter()
            .find(|u| u.category == category)
            .unwrap();
        let level = self.get_upgrade_level(category);
        if level >= upgrade.max_level {
            return false;
        }
        self.currency >= upgrade.cost_at_level(level)
    }

    pub fn buy_upgrade(&mut self, category: UpgradeCategory, audio: &mut AudioManager) -> bool {
        let upgrade = Upgrade::all()
            .into_iter()
            .find(|u| u.category == category)
            .unwrap();
        let level = self.get_upgrade_level(category);
        if level >= upgrade.max_level {
            return false;
        }
        let cost = upgrade.cost_at_level(level);
        if self.spend_currency(cost) {
            *self.upgrades.entry(category).or_insert(0) += 1;
            audio.play_sound("upgrade");
            true
        } else {
            false
        }
    }

    pub fn get_throw_power_multiplier(&self) -> f32 {
        1.0 + self.get_effect(UpgradeCategory::ThrowPower)
    }

    pub fn get_charge_rate_multiplier(&self) -> f32 {
        1.0 + self.get_effect(UpgradeCategory::ThrowSpeed)
    }

    pub fn get_spin_multiplier(&self) -> f32 {
        1.0 + self.get_effect(UpgradeCategory::SpinControl)
    }

    pub fn get_bounce_multiplier(&self) -> f32 {
        1.0 + self.get_effect(UpgradeCategory::Bounce)
    }

    pub fn get_critical_chance(&self) -> f32 {
        0.05 + self.get_effect(UpgradeCategory::CriticalImpact)
    }

    pub fn get_critical_damage_multiplier(&self) -> f32 {
        2.0 + self.get_effect(UpgradeCategory::CriticalImpact)
    }

    pub fn get_charge_efficiency(&self) -> f32 {
        1.0 + self.get_effect(UpgradeCategory::ChargeEfficiency)
    }

    pub fn get_combo_multiplier(&self) -> f32 {
        1.0 + self.get_effect(UpgradeCategory::ComboMultiplier)
    }

    pub fn get_accuracy_bonus(&self) -> f32 {
        self.get_effect(UpgradeCategory::Accuracy)
    }

    pub fn has_special_throws(&self) -> bool {
        self.get_upgrade_level(UpgradeCategory::SpecialThrows) > 0
    }

    pub fn get_auto_throw_interval(&self) -> f32 {
        let level = self.get_upgrade_level(UpgradeCategory::AutoThrower);
        if level == 0 {
            0.0
        } else {
            3.0 - level as f32 * 0.5
        }
    }

    fn get_effect(&self, category: UpgradeCategory) -> f32 {
        let upgrade = Upgrade::all()
            .into_iter()
            .find(|u| u.category == category)
            .unwrap();
        upgrade.effect_at_level(self.get_upgrade_level(category))
    }

    pub fn record_throw(&mut self, distance: f32, score: u64, combo: u32, _throw_type: &str) {
        self.statistics.total_throws += 1;
        if distance > self.statistics.best_distance {
            self.statistics.best_distance = distance;
        }
        if score > self.statistics.best_score {
            self.statistics.best_score = score;
        }
        if combo > self.statistics.highest_combo {
            self.statistics.highest_combo = combo;
        }
    }

    pub fn record_critical(&mut self) {
        self.statistics.critical_hits += 1;
    }

    pub fn record_perfect_throw(&mut self) {
        self.statistics.perfect_throws += 1;
    }

    pub fn update_achievement_progress(
        &mut self,
        id: &str,
        progress: f32,
        audio: &mut AudioManager,
    ) {
        if let Some(ach) = self.achievements.get_mut(id) {
            let was_unlocked = ach.unlocked;
            ach.progress = progress.clamp(0.0, 1.0);
            if ach.progress >= 1.0 && !was_unlocked {
                ach.unlocked = true;
                ach.unlocked_at = Some(
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_secs(),
                );
                if let Some(def) = self.achievement_list.iter().find(|a| a.id == id) {
                    self.add_currency(def.reward);
                    audio.play_sound("success_chime");
                }
            }
        }
    }

    pub fn update_upgrades(&mut self, dt: f32, audio: &mut AudioManager, settings: &Settings) {
        let clicked: Vec<UpgradeCategory> = self
            .upgrade_buttons
            .iter()
            .filter(|btn| {
                btn.button.rect.contains(mouse_pos()) && is_mouse_button_released(MouseButton::Left)
            })
            .map(|btn| btn.category)
            .collect();

        for btn in &mut self.upgrade_buttons {
            btn.button.update(dt, mouse_pos());
        }

        for category in clicked {
            if self.can_afford_upgrade(category) {
                self.buy_upgrade(category, audio);
            }
        }

        if settings.controls.menu_key.pressed() {
            self.show_upgrades = false;
        }
    }

    pub fn should_return_from_upgrades(&self) -> bool {
        !self.show_upgrades
    }

    pub fn update_achievements(&mut self, _dt: f32, settings: &Settings) {
        if settings.controls.menu_key.pressed() {
            self.show_achievements = false;
        }
    }

    pub fn should_return_from_achievements(&self) -> bool {
        !self.show_achievements
    }

    pub fn update_statistics(&mut self, _dt: f32, settings: &Settings) {
        if settings.controls.menu_key.pressed() {
            self.show_statistics = false;
        }
    }

    pub fn should_return_from_statistics(&self) -> bool {
        !self.show_statistics
    }

    pub fn draw_upgrades(&self, _assets: &AssetManager, ui: &UiManager) {
        let center = Vec2::new(screen_width() / 2.0, screen_height() / 2.0);
        let panel_w = 700.0;
        let panel_h = 650.0;
        let x = center.x - panel_w / 2.0;
        let y = center.y - panel_h / 2.0;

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
            ui.theme.border,
        );

        let title = "UPGRADES";
        let title_dims = measure_text(title, ui.font("bold"), 32, 1.0);
        draw_text_ex(
            title,
            x + panel_w / 2.0 - title_dims.width / 2.0,
            y + 50.0,
            TextParams {
                font: ui.font("bold"),
                font_size: 32,
                color: ui.theme.primary,
                ..Default::default()
            },
        );

        let bolts_text = format!("BOLTS: {}", self.currency);
        let bolts_dims = measure_text(&bolts_text, ui.font("bold"), 20, 1.0);
        draw_text_ex(
            &bolts_text,
            x + panel_w - 30.0 - bolts_dims.width,
            y + 55.0,
            TextParams {
                font: ui.font("bold"),
                font_size: 20,
                color: ui.theme.primary,
                ..Default::default()
            },
        );

        let upgrades = Upgrade::all();
        for (i, upgrade) in upgrades.iter().enumerate() {
            let btn_y = y + 100.0 + i as f32 * 60.0;
            let level = self.get_upgrade_level(upgrade.category);
            let maxed = level >= upgrade.max_level;
            let cost = upgrade.cost_at_level(level);
            let can_afford = self.currency >= cost && !maxed;

            let bg_color = if maxed {
                ui.theme.success
            } else if can_afford {
                ui.theme.surface_elevated
            } else {
                ui.theme.surface
            };
            draw_rectangle_rounded(
                Rect::new(x + 20.0, btn_y, panel_w - 40.0, 50.0),
                0.2,
                10,
                bg_color,
            );
            draw_rectangle_rounded_lines(
                Rect::new(x + 20.0, btn_y, panel_w - 40.0, 50.0),
                0.2,
                10,
                1.0,
                if maxed {
                    ui.theme.success
                } else {
                    ui.theme.border
                },
            );

            let icon_text = format!("{}  {}", upgrade.icon, upgrade.name);
            draw_text_ex(
                &icon_text,
                x + 30.0,
                btn_y + 22.0,
                TextParams {
                    font: ui.font("bold"),
                    font_size: 18,
                    color: if maxed {
                        ui.theme.text_primary
                    } else {
                        ui.theme.text_primary
                    },
                    ..Default::default()
                },
            );

            draw_text_ex(
                upgrade.description,
                x + 30.0,
                btn_y + 42.0,
                TextParams {
                    font: ui.font("regular"),
                    font_size: 12,
                    color: ui.theme.text_secondary,
                    ..Default::default()
                },
            );

            let level_text = if maxed {
                "MAX".to_string()
            } else {
                format!("Lv. {}/{}", level, upgrade.max_level)
            };
            let level_dims = measure_text(&level_text, ui.font("bold"), 16, 1.0);
            draw_text_ex(
                &level_text,
                x + panel_w - 50.0 - level_dims.width,
                btn_y + 22.0,
                TextParams {
                    font: ui.font("bold"),
                    font_size: 16,
                    color: if maxed {
                        ui.theme.text_primary
                    } else {
                        ui.theme.text_secondary
                    },
                    ..Default::default()
                },
            );

            if !maxed {
                let cost_text = format!("{} BOLTS", cost);
                let cost_dims = measure_text(&cost_text, ui.font("regular"), 14, 1.0);
                let cost_color = if can_afford {
                    ui.theme.primary
                } else {
                    ui.theme.error
                };
                draw_text_ex(
                    &cost_text,
                    x + panel_w - 50.0 - cost_dims.width,
                    btn_y + 42.0,
                    TextParams {
                        font: ui.font("regular"),
                        font_size: 14,
                        color: cost_color,
                        ..Default::default()
                    },
                );

                let _buy_btn = Button::new(
                    Rect::new(x + panel_w - 220.0, btn_y + 5.0, 100.0, 40.0),
                    "BUY",
                );
                // Note: actual button interaction handled in update_upgrades
            }
        }

        let hint = "Press ESC to return";
        let hint_dims = measure_text(hint, ui.font("regular"), 14, 1.0);
        draw_text_ex(
            hint,
            x + panel_w / 2.0 - hint_dims.width / 2.0,
            y + panel_h - 20.0,
            TextParams {
                font: ui.font("regular"),
                font_size: 14,
                color: ui.theme.text_disabled,
                ..Default::default()
            },
        );
    }

    pub fn draw_achievements(&self, _assets: &AssetManager, ui: &UiManager) {
        let center = Vec2::new(screen_width() / 2.0, screen_height() / 2.0);
        let panel_w = 800.0;
        let panel_h = 650.0;
        let x = center.x - panel_w / 2.0;
        let y = center.y - panel_h / 2.0;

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
            ui.theme.border,
        );

        let title = "ACHIEVEMENTS";
        let title_dims = measure_text(title, ui.font("bold"), 32, 1.0);
        draw_text_ex(
            title,
            x + panel_w / 2.0 - title_dims.width / 2.0,
            y + 50.0,
            TextParams {
                font: ui.font("bold"),
                font_size: 32,
                color: ui.theme.primary,
                ..Default::default()
            },
        );

        let unlocked_count = self.achievements.values().filter(|a| a.unlocked).count();
        let total_count = self.achievements.len();
        let progress_text = format!("{}/{} UNLOCKED", unlocked_count, total_count);
        let progress_dims = measure_text(&progress_text, ui.font("regular"), 16, 1.0);
        draw_text_ex(
            &progress_text,
            x + panel_w / 2.0 - progress_dims.width / 2.0,
            y + 85.0,
            TextParams {
                font: ui.font("regular"),
                font_size: 16,
                color: ui.theme.text_secondary,
                ..Default::default()
            },
        );

        let categories: Vec<_> = self.achievement_list.iter().map(|a| a.category).collect();
        let mut seen = std::collections::HashSet::new();
        let unique_categories: Vec<_> =
            categories.into_iter().filter(|c| seen.insert(*c)).collect();

        let mut draw_y = y + 110.0;
        for category in unique_categories {
            let cat_name = format!("{:?}", category).to_uppercase();
            draw_text_ex(
                &cat_name,
                x + 30.0,
                draw_y,
                TextParams {
                    font: ui.font("bold"),
                    font_size: 16,
                    color: ui.theme.primary,
                    ..Default::default()
                },
            );
            draw_y += 25.0;

            for ach in &self.achievement_list {
                if ach.category != category {
                    continue;
                }
                if ach.hidden
                    && !self
                        .achievements
                        .get(ach.id)
                        .map(|p| p.unlocked)
                        .unwrap_or(false)
                {
                    continue;
                }

                let progress = self.achievements.get(ach.id).cloned().unwrap_or_default();
                let unlocked = progress.unlocked;

                let bg_color = if unlocked {
                    ui.theme.success
                } else {
                    ui.theme.surface
                };
                draw_rectangle_rounded(
                    Rect::new(x + 30.0, draw_y, panel_w - 60.0, 55.0),
                    0.2,
                    10,
                    bg_color,
                );
                draw_rectangle_rounded_lines(
                    Rect::new(x + 30.0, draw_y, panel_w - 60.0, 55.0),
                    0.2,
                    10,
                    1.0,
                    if unlocked {
                        ui.theme.success
                    } else {
                        ui.theme.border
                    },
                );

                let icon_color = if unlocked {
                    ui.theme.text_primary
                } else {
                    ui.theme.text_disabled
                };
                draw_text_ex(
                    ach.icon,
                    x + 40.0,
                    draw_y + 30.0,
                    TextParams {
                        font: ui.font("regular"),
                        font_size: 24,
                        color: icon_color,
                        ..Default::default()
                    },
                );

                let name_color = if unlocked {
                    ui.theme.text_primary
                } else {
                    ui.theme.text_secondary
                };
                draw_text_ex(
                    ach.name,
                    x + 80.0,
                    draw_y + 22.0,
                    TextParams {
                        font: ui.font("bold"),
                        font_size: 16,
                        color: name_color,
                        ..Default::default()
                    },
                );

                let desc_color = if unlocked {
                    ui.theme.text_secondary
                } else {
                    ui.theme.text_disabled
                };
                draw_text_ex(
                    ach.description,
                    x + 80.0,
                    draw_y + 42.0,
                    TextParams {
                        font: ui.font("regular"),
                        font_size: 12,
                        color: desc_color,
                        ..Default::default()
                    },
                );

                if !unlocked && !ach.hidden {
                    let prog_text = format!("{:.0}%", progress.progress * 100.0);
                    draw_text_ex(
                        &prog_text,
                        x + panel_w - 100.0,
                        draw_y + 30.0,
                        TextParams {
                            font: ui.font("bold"),
                            font_size: 16,
                            color: ui.theme.warning,
                            ..Default::default()
                        },
                    );
                } else if unlocked {
                    draw_text_ex(
                        "UNLOCKED",
                        x + panel_w - 130.0,
                        draw_y + 30.0,
                        TextParams {
                            font: ui.font("bold"),
                            font_size: 14,
                            color: ui.theme.success,
                            ..Default::default()
                        },
                    );
                }

                draw_y += 60.0;
            }
            draw_y += 10.0;
        }

        let hint = "Press ESC to return";
        let hint_dims = measure_text(hint, ui.font("regular"), 14, 1.0);
        draw_text_ex(
            hint,
            x + panel_w / 2.0 - hint_dims.width / 2.0,
            y + panel_h - 20.0,
            TextParams {
                font: ui.font("regular"),
                font_size: 14,
                color: ui.theme.text_disabled,
                ..Default::default()
            },
        );
    }

    pub fn draw_statistics(&self, _assets: &AssetManager, ui: &UiManager) {
        let center = Vec2::new(screen_width() / 2.0, screen_height() / 2.0);
        let panel_w = 600.0;
        let panel_h = 650.0;
        let x = center.x - panel_w / 2.0;
        let y = center.y - panel_h / 2.0;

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
            ui.theme.border,
        );

        let title = "STATISTICS";
        let title_dims = measure_text(title, ui.font("bold"), 32, 1.0);
        draw_text_ex(
            title,
            x + panel_w / 2.0 - title_dims.width / 2.0,
            y + 50.0,
            TextParams {
                font: ui.font("bold"),
                font_size: 32,
                color: ui.theme.primary,
                ..Default::default()
            },
        );

        let stats = [
            (
                "Total Playtime",
                format!("{:.1}h", self.statistics.total_playtime / 3600.0),
            ),
            ("Total Throws", self.statistics.total_throws.to_string()),
            (
                "Best Distance",
                format!("{:.1}m", self.statistics.best_distance / 10.0),
            ),
            ("Best Score", self.statistics.best_score.to_string()),
            (
                "Highest Combo",
                format!("x{}", self.statistics.highest_combo),
            ),
            ("Critical Hits", self.statistics.critical_hits.to_string()),
            ("Perfect Throws", self.statistics.perfect_throws.to_string()),
            (
                "Bolts Collected",
                self.statistics.bolts_collected.to_string(),
            ),
            ("Bolts Spent", self.statistics.bolts_spent.to_string()),
            (
                "Bosses Defeated",
                self.statistics.bosses_defeated.to_string(),
            ),
            (
                "Enemies Destroyed",
                self.statistics.enemies_destroyed.to_string(),
            ),
            (
                "Damage Dealt",
                format!("{:.0}", self.statistics.damage_dealt),
            ),
        ];

        for (i, (label, value)) in stats.iter().enumerate() {
            let row_y = y + 100.0 + i as f32 * 40.0;
            let _label_dims = measure_text(label, ui.font("regular"), 18, 1.0);
            draw_text_ex(
                label,
                x + 40.0,
                row_y + 22.0,
                TextParams {
                    font: ui.font("regular"),
                    font_size: 18,
                    color: ui.theme.text_secondary,
                    ..Default::default()
                },
            );

            let value_dims = measure_text(value, ui.font("bold"), 18, 1.0);
            draw_text_ex(
                value,
                x + panel_w - 40.0 - value_dims.width,
                row_y + 22.0,
                TextParams {
                    font: ui.font("bold"),
                    font_size: 18,
                    color: ui.theme.primary,
                    ..Default::default()
                },
            );

            if i < stats.len() - 1 {
                draw_line(
                    x + 40.0,
                    row_y + 35.0,
                    x + panel_w - 40.0,
                    row_y + 35.0,
                    1.0,
                    ui.theme.border,
                );
            }
        }

        let hint = "Press ESC to return";
        let hint_dims = measure_text(hint, ui.font("regular"), 14, 1.0);
        draw_text_ex(
            hint,
            x + panel_w / 2.0 - hint_dims.width / 2.0,
            y + panel_h - 20.0,
            TextParams {
                font: ui.font("regular"),
                font_size: 14,
                color: ui.theme.text_disabled,
                ..Default::default()
            },
        );
    }
}

impl Default for Statistics {
    fn default() -> Self {
        Self {
            total_playtime: 0.0,
            total_throws: 0,
            best_distance: 0.0,
            best_score: 0,
            highest_combo: 0,
            critical_hits: 0,
            perfect_throws: 0,
            bolts_collected: 0,
            bolts_spent: 0,
            bosses_defeated: 0,
            enemies_destroyed: 0,
            damage_dealt: 0.0,
        }
    }
}

impl Default for AchievementProgress {
    fn default() -> Self {
        Self {
            unlocked: false,
            progress: 0.0,
            unlocked_at: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upgrade_cost_grows_with_level() {
        let upgrade = Upgrade::all()
            .into_iter()
            .find(|u| u.category == UpgradeCategory::ThrowPower)
            .unwrap();
        let c0 = upgrade.cost_at_level(0);
        let c1 = upgrade.cost_at_level(1);
        let c2 = upgrade.cost_at_level(2);
        assert_eq!(c0, upgrade.base_cost);
        assert!(c1 > c0 && c2 > c1);
    }

    #[test]
    fn buy_upgrade_spends_and_levels() {
        let mut prog = Progression::new();
        let mut audio = crate::audio::AudioManager::silent_for_tests();
        let upgrade = Upgrade::all()
            .into_iter()
            .find(|u| u.category == UpgradeCategory::ThrowPower)
            .unwrap();
        let cost = upgrade.cost_at_level(0);

        assert!(!prog.buy_upgrade(UpgradeCategory::ThrowPower, &mut audio)); // broke
        prog.add_currency(cost);
        assert!(prog.buy_upgrade(UpgradeCategory::ThrowPower, &mut audio));
        assert_eq!(prog.get_upgrade_level(UpgradeCategory::ThrowPower), 1);
        assert_eq!(prog.currency(), 0);
        assert!(prog.get_throw_power_multiplier() > 1.0);
    }

    #[test]
    fn buy_at_max_level_fails() {
        let mut prog = Progression::new();
        let mut audio = crate::audio::AudioManager::silent_for_tests();
        let upgrade = Upgrade::all()
            .into_iter()
            .find(|u| u.category == UpgradeCategory::Bounce)
            .unwrap();
        prog.upgrades
            .insert(UpgradeCategory::Bounce, upgrade.max_level);
        prog.add_currency(1_000_000);
        assert!(!prog.buy_upgrade(UpgradeCategory::Bounce, &mut audio));
        assert!(!prog.can_afford_upgrade(UpgradeCategory::Bounce));
    }
}
