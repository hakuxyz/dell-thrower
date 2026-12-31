use macroquad::prelude::*;

fn mouse_pos() -> Vec2 {
    Vec2::new(mouse_position().0, mouse_position().1)
}
use crate::assets::AssetManager;
use crate::audio::AudioManager;
use crate::game::progression::Progression;
use crate::settings::Settings;
use crate::ui::{
    draw_rectangle_rounded, draw_rectangle_rounded_lines, Button, ButtonStyle, UiManager,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GarageTab {
    Dells,
    Equipment,
    Cosmetics,
}

pub struct Garage {
    current_tab: GarageTab,
    selected_dell: Option<DellModel>,
    selected_equipment: Option<Equipment>,
    selected_cosmetic: Option<Cosmetic>,
    scroll_offset: f32,
    return_to_menu: bool,
    tabs: Vec<TabButton>,
}

#[derive(Clone, Debug)]
struct TabButton {
    rect: Rect,
    label: &'static str,
    tab: GarageTab,
    button: Button,
}

impl Garage {
    pub fn new() -> Self {
        let tabs = vec![
            TabButton {
                rect: Rect::new(0.0, 0.0, 150.0, 50.0),
                label: "DELLS",
                tab: GarageTab::Dells,
                button: Button::new(Rect::new(0.0, 0.0, 150.0, 50.0), "DELLS"),
            },
            TabButton {
                rect: Rect::new(0.0, 0.0, 150.0, 50.0),
                label: "EQUIPMENT",
                tab: GarageTab::Equipment,
                button: Button::new(Rect::new(0.0, 0.0, 150.0, 50.0), "EQUIPMENT"),
            },
            TabButton {
                rect: Rect::new(0.0, 0.0, 150.0, 50.0),
                label: "COSMETICS",
                tab: GarageTab::Cosmetics,
                button: Button::new(Rect::new(0.0, 0.0, 150.0, 50.0), "COSMETICS"),
            },
        ];

        Self {
            current_tab: GarageTab::Dells,
            selected_dell: None,
            selected_equipment: None,
            selected_cosmetic: None,
            scroll_offset: 0.0,
            return_to_menu: false,
            tabs,
        }
    }

    pub fn update(
        &mut self,
        dt: f32,
        progression: &mut Progression,
        audio: &mut AudioManager,
        settings: &Settings,
    ) {
        let center_x = screen_width() / 2.0;
        let tab_y = 100.0;
        let total_width = self.tabs.len() as f32 * 160.0;
        let start_x = center_x - total_width / 2.0;

        for (i, tab) in self.tabs.iter_mut().enumerate() {
            tab.rect = Rect::new(start_x + i as f32 * 160.0, tab_y, 150.0, 50.0);
            tab.button.rect = tab.rect;
            tab.button.style = if tab.tab == self.current_tab {
                ButtonStyle::Primary
            } else {
                ButtonStyle::Secondary
            };
            if tab.button.update(dt, mouse_pos()) {
                self.current_tab = tab.tab;
                audio.play_sound("menu_select");
            }
        }

        match self.current_tab {
            GarageTab::Dells => self.update_dells_tab(dt, progression, audio),
            GarageTab::Equipment => self.update_equipment_tab(dt, progression, audio),
            GarageTab::Cosmetics => self.update_cosmetics_tab(dt, progression, audio),
        }

        if settings.controls.menu_key.pressed() {
            self.return_to_menu = true;
        }
    }

    fn update_dells_tab(
        &mut self,
        dt: f32,
        progression: &mut Progression,
        audio: &mut AudioManager,
    ) {
        let unlocked = progression.save_data.unlocked_dells.clone();
        let equipped = progression.save_data.equipped_dell;

        let start_y = 180.0;
        let item_height = 120.0;
        let items_per_row = 3;
        let item_width = 250.0;
        let spacing = 30.0;
        let total_width = items_per_row as f32 * item_width + (items_per_row - 1) as f32 * spacing;
        let start_x = (screen_width() - total_width) / 2.0;

        for (i, &model) in unlocked.iter().enumerate() {
            let row = i / items_per_row;
            let col = i % items_per_row;
            let x = start_x + col as f32 * (item_width + spacing);
            let y = start_y + row as f32 * (item_height + spacing) - self.scroll_offset;

            let rect = Rect::new(x, y, item_width, item_height);
            if rect.contains(mouse_pos()) && is_mouse_button_released(MouseButton::Left) {
                self.selected_dell = Some(model);
                if model != equipped {
                    progression.save_data.equip_dell(model);
                    audio.play_sound("upgrade");
                }
            }
        }

        if is_key_down(KeyCode::Up) {
            self.scroll_offset = (self.scroll_offset - 500.0 * dt).max(0.0);
        }
        if is_key_down(KeyCode::Down) {
            self.scroll_offset += 500.0 * dt;
        }
    }

    fn update_equipment_tab(
        &mut self,
        dt: f32,
        progression: &mut Progression,
        audio: &mut AudioManager,
    ) {
        let unlocked = progression.save_data.equipment.clone();
        let equipped = progression.save_data.equipped_equipment.clone();

        let start_y = 180.0;
        let item_height = 100.0;
        let item_width = 500.0;
        let spacing = 20.0;
        let start_x = (screen_width() - item_width) / 2.0;

        for (i, &equip) in unlocked.iter().enumerate() {
            let y = start_y + i as f32 * (item_height + spacing) - self.scroll_offset;
            let rect = Rect::new(start_x, y, item_width, item_height);

            let is_equipped = equipped.contains(&equip);
            if rect.contains(mouse_pos()) && is_mouse_button_released(MouseButton::Left) {
                self.selected_equipment = Some(equip);
                if is_equipped {
                    progression.save_data.unequip_equipment(equip);
                } else {
                    progression.save_data.equip_equipment(equip);
                }
                audio.play_sound("menu_select");
            }
        }

        if is_key_down(KeyCode::Up) {
            self.scroll_offset = (self.scroll_offset - 500.0 * dt).max(0.0);
        }
        if is_key_down(KeyCode::Down) {
            self.scroll_offset += 500.0 * dt;
        }
    }

    fn update_cosmetics_tab(
        &mut self,
        dt: f32,
        progression: &mut Progression,
        audio: &mut AudioManager,
    ) {
        let unlocked = progression.save_data.cosmetics.clone();
        let equipped = progression.save_data.equipped_cosmetics.clone();

        let start_y = 180.0;
        let item_size = 100.0;
        let items_per_row = 5;
        let spacing = 20.0;
        let total_width = items_per_row as f32 * item_size + (items_per_row - 1) as f32 * spacing;
        let start_x = (screen_width() - total_width) / 2.0;

        for (i, &cosmetic) in unlocked.iter().enumerate() {
            let row = i / items_per_row;
            let col = i % items_per_row;
            let x = start_x + col as f32 * (item_size + spacing);
            let y = start_y + row as f32 * (item_size + spacing) - self.scroll_offset;

            let rect = Rect::new(x, y, item_size, item_size);
            let is_equipped = equipped.contains(&cosmetic);
            if rect.contains(mouse_pos()) && is_mouse_button_released(MouseButton::Left) {
                self.selected_cosmetic = Some(cosmetic);
                if is_equipped {
                    progression.save_data.unequip_cosmetic(cosmetic);
                } else {
                    progression.save_data.equip_cosmetic(cosmetic);
                }
                audio.play_sound("menu_select");
            }
        }

        if is_key_down(KeyCode::Up) {
            self.scroll_offset = (self.scroll_offset - 500.0 * dt).max(0.0);
        }
        if is_key_down(KeyCode::Down) {
            self.scroll_offset += 500.0 * dt;
        }
    }

    pub fn should_return(&self) -> bool {
        self.return_to_menu
    }

    pub fn draw(&self, assets: &AssetManager, ui: &UiManager, progression: &Progression) {
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            ui.theme.background,
        );

        let title = "GARAGE";
        let title_dims = measure_text(title, ui.font("bold"), 40, 1.0);
        draw_text_ex(
            title,
            screen_width() / 2.0 - title_dims.width / 2.0,
            50.0,
            TextParams {
                font: ui.font("bold"),
                font_size: 40,
                color: ui.theme.primary,
                ..Default::default()
            },
        );

        for tab in &self.tabs {
            tab.button.draw(&ui.theme, ui.font("bold"), 16.0);
        }

        match self.current_tab {
            GarageTab::Dells => self.draw_dells_tab(assets, ui, progression),
            GarageTab::Equipment => self.draw_equipment_tab(assets, ui, progression),
            GarageTab::Cosmetics => self.draw_cosmetics_tab(assets, ui, progression),
        }

        let hint = "Press ESC to return to menu";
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

    fn draw_dells_tab(&self, assets: &AssetManager, ui: &UiManager, progression: &Progression) {
        let save = &progression.save_data;
        let unlocked = &save.unlocked_dells;
        let equipped = save.equipped_dell;

        let start_y = 180.0;
        let item_height = 120.0;
        let items_per_row = 3;
        let item_width = 250.0;
        let spacing = 30.0;
        let total_width = items_per_row as f32 * item_width + (items_per_row - 1) as f32 * spacing;
        let start_x = (screen_width() - total_width) / 2.0;

        for (i, &model) in unlocked.iter().enumerate() {
            let row = i / items_per_row;
            let col = i % items_per_row;
            let x = start_x + col as f32 * (item_width + spacing);
            let y = start_y + row as f32 * (item_height + spacing) - self.scroll_offset;

            if y + item_height < 180.0 || y > screen_height() {
                continue;
            }

            let is_equipped = model == equipped;
            let is_selected = self.selected_dell == Some(model);

            let bg_color = if is_equipped {
                ui.theme.primary
            } else if is_selected {
                ui.theme.surface_elevated
            } else {
                ui.theme.surface
            };
            let border_color = if is_equipped {
                ui.theme.primary
            } else if is_selected {
                ui.theme.border_focus
            } else {
                ui.theme.border
            };

            draw_rectangle_rounded(Rect::new(x, y, item_width, item_height), 0.1, 12, bg_color);
            draw_rectangle_rounded_lines(
                Rect::new(x, y, item_width, item_height),
                0.1,
                12,
                2.0,
                border_color,
            );

            let model_name = model.name();
            let name_dims = measure_text(model_name, ui.font("bold"), 18, 1.0);
            let text_color = if is_equipped {
                ui.theme.text_primary
            } else {
                ui.theme.text_primary
            };
            draw_text_ex(
                model_name,
                x + item_width / 2.0 - name_dims.width / 2.0,
                y + 30.0,
                TextParams {
                    font: ui.font("bold"),
                    font_size: 18,
                    color: text_color,
                    ..Default::default()
                },
            );

            assets.draw_dell(
                model.asset_name(),
                Vec2::new(x + item_width / 2.0, y + 70.0),
                0.0,
                0.8,
                text_color,
            );

            let stats = model.stats();
            let stats_text = format!(
                "PWR: {}  SPD: {}  SPN: {}",
                stats.power, stats.speed, stats.spin
            );
            let stats_dims = measure_text(&stats_text, ui.font("regular"), 12, 1.0);
            draw_text_ex(
                &stats_text,
                x + item_width / 2.0 - stats_dims.width / 2.0,
                y + 105.0,
                TextParams {
                    font: ui.font("regular"),
                    font_size: 12,
                    color: ui.theme.text_secondary,
                    ..Default::default()
                },
            );

            if is_equipped {
                let eq_text = "EQUIPPED";
                let eq_dims = measure_text(eq_text, ui.font("bold"), 12, 1.0);
                draw_text_ex(
                    eq_text,
                    x + item_width / 2.0 - eq_dims.width / 2.0,
                    y + item_height - 15.0,
                    TextParams {
                        font: ui.font("bold"),
                        font_size: 12,
                        color: ui.theme.text_primary,
                        ..Default::default()
                    },
                );
            }
        }

        let locked_models = DellModel::all()
            .into_iter()
            .filter(|m| !unlocked.contains(m))
            .collect::<Vec<_>>();
        if !locked_models.is_empty() {
            let locked_y = start_y
                + (unlocked.len() / items_per_row + 1) as f32 * (item_height + spacing)
                - self.scroll_offset;
            draw_text_ex(
                "LOCKED MODELS",
                start_x,
                locked_y - 10.0,
                TextParams {
                    font: ui.font("bold"),
                    font_size: 14,
                    color: ui.theme.text_disabled,
                    ..Default::default()
                },
            );

            for (i, model) in locked_models.iter().enumerate() {
                let row = i / items_per_row;
                let col = i % items_per_row;
                let x = start_x + col as f32 * (item_width + spacing);
                let y = locked_y + row as f32 * (item_height + spacing);

                if y + item_height < 180.0 || y > screen_height() {
                    continue;
                }

                draw_rectangle_rounded(
                    Rect::new(x, y, item_width, item_height),
                    0.1,
                    12,
                    ui.theme.surface,
                );
                draw_rectangle_rounded_lines(
                    Rect::new(x, y, item_width, item_height),
                    0.1,
                    12,
                    1.0,
                    ui.theme.border,
                );

                let name_dims = measure_text("???", ui.font("bold"), 18, 1.0);
                draw_text_ex(
                    "???",
                    x + item_width / 2.0 - name_dims.width / 2.0,
                    y + 30.0,
                    TextParams {
                        font: ui.font("bold"),
                        font_size: 18,
                        color: ui.theme.text_disabled,
                        ..Default::default()
                    },
                );

                draw_text_ex(
                    model.unlock_hint(),
                    x + 15.0,
                    y + 80.0,
                    TextParams {
                        font: ui.font("regular"),
                        font_size: 11,
                        color: ui.theme.text_disabled,
                        ..Default::default()
                    },
                );
            }
        }
    }

    fn draw_equipment_tab(
        &self,
        _assets: &AssetManager,
        ui: &UiManager,
        progression: &Progression,
    ) {
        let save = &progression.save_data;
        let unlocked = &save.equipment;
        let equipped = &save.equipped_equipment;

        let start_y = 180.0;
        let item_height = 100.0;
        let item_width = 500.0;
        let spacing = 20.0;
        let start_x = (screen_width() - item_width) / 2.0;

        if unlocked.is_empty() {
            let text = "No equipment unlocked yet. Complete challenges to unlock!";
            let dims = measure_text(text, ui.font("regular"), 16, 1.0);
            draw_text_ex(
                text,
                screen_width() / 2.0 - dims.width / 2.0,
                screen_height() / 2.0,
                TextParams {
                    font: ui.font("regular"),
                    font_size: 16,
                    color: ui.theme.text_secondary,
                    ..Default::default()
                },
            );
            return;
        }

        for (i, &equip) in unlocked.iter().enumerate() {
            let y = start_y + i as f32 * (item_height + spacing) - self.scroll_offset;
            if y + item_height < 180.0 || y > screen_height() {
                continue;
            }

            let is_equipped = equipped.contains(&equip);
            let is_selected = self.selected_equipment == Some(equip);

            let bg_color = if is_equipped {
                ui.theme.primary
            } else if is_selected {
                ui.theme.surface_elevated
            } else {
                ui.theme.surface
            };
            let border_color = if is_equipped {
                ui.theme.primary
            } else if is_selected {
                ui.theme.border_focus
            } else {
                ui.theme.border
            };

            draw_rectangle_rounded(
                Rect::new(start_x, y, item_width, item_height),
                0.1,
                12,
                bg_color,
            );
            draw_rectangle_rounded_lines(
                Rect::new(start_x, y, item_width, item_height),
                0.1,
                12,
                2.0,
                border_color,
            );

            let icon = equip.icon();
            draw_text_ex(
                icon,
                start_x + 20.0,
                y + 35.0,
                TextParams {
                    font: ui.font("regular"),
                    font_size: 28,
                    color: if is_equipped {
                        ui.theme.text_primary
                    } else {
                        ui.theme.text_primary
                    },
                    ..Default::default()
                },
            );

            let name = equip.name();
            draw_text_ex(
                name,
                start_x + 70.0,
                y + 30.0,
                TextParams {
                    font: ui.font("bold"),
                    font_size: 20,
                    color: if is_equipped {
                        ui.theme.text_primary
                    } else {
                        ui.theme.text_primary
                    },
                    ..Default::default()
                },
            );

            let desc = equip.description();
            draw_text_ex(
                desc,
                start_x + 70.0,
                y + 55.0,
                TextParams {
                    font: ui.font("regular"),
                    font_size: 14,
                    color: ui.theme.text_secondary,
                    ..Default::default()
                },
            );

            let effect = equip.effect_text();
            draw_text_ex(
                effect,
                start_x + 70.0,
                y + 75.0,
                TextParams {
                    font: ui.font("regular"),
                    font_size: 12,
                    color: ui.theme.primary,
                    ..Default::default()
                },
            );

            if is_equipped {
                draw_text_ex(
                    "EQUIPPED",
                    start_x + item_width - 120.0,
                    y + 35.0,
                    TextParams {
                        font: ui.font("bold"),
                        font_size: 14,
                        color: ui.theme.text_primary,
                        ..Default::default()
                    },
                );
            } else {
                draw_text_ex(
                    "CLICK TO EQUIP",
                    start_x + item_width - 160.0,
                    y + 35.0,
                    TextParams {
                        font: ui.font("regular"),
                        font_size: 12,
                        color: ui.theme.text_disabled,
                        ..Default::default()
                    },
                );
            }
        }
    }

    fn draw_cosmetics_tab(
        &self,
        _assets: &AssetManager,
        ui: &UiManager,
        progression: &Progression,
    ) {
        let save = &progression.save_data;
        let unlocked = &save.cosmetics;
        let equipped = &save.equipped_cosmetics;

        let start_y = 180.0;
        let item_size = 100.0;
        let items_per_row = 5;
        let spacing = 20.0;
        let total_width = items_per_row as f32 * item_size + (items_per_row - 1) as f32 * spacing;
        let start_x = (screen_width() - total_width) / 2.0;

        if unlocked.is_empty() {
            let text = "No cosmetics unlocked yet. Find secrets and complete achievements!";
            let dims = measure_text(text, ui.font("regular"), 16, 1.0);
            draw_text_ex(
                text,
                screen_width() / 2.0 - dims.width / 2.0,
                screen_height() / 2.0,
                TextParams {
                    font: ui.font("regular"),
                    font_size: 16,
                    color: ui.theme.text_secondary,
                    ..Default::default()
                },
            );
            return;
        }

        for (i, &cosmetic) in unlocked.iter().enumerate() {
            let row = i / items_per_row;
            let col = i % items_per_row;
            let x = start_x + col as f32 * (item_size + spacing);
            let y = start_y + row as f32 * (item_size + spacing) - self.scroll_offset;

            if y + item_size < 180.0 || y > screen_height() {
                continue;
            }

            let is_equipped = equipped.contains(&cosmetic);
            let is_selected = self.selected_cosmetic == Some(cosmetic);

            let bg_color = if is_equipped {
                ui.theme.primary
            } else if is_selected {
                ui.theme.surface_elevated
            } else {
                ui.theme.surface
            };
            let border_color = if is_equipped {
                ui.theme.primary
            } else if is_selected {
                ui.theme.border_focus
            } else {
                ui.theme.border
            };

            draw_rectangle_rounded(Rect::new(x, y, item_size, item_size), 0.2, 12, bg_color);
            draw_rectangle_rounded_lines(
                Rect::new(x, y, item_size, item_size),
                0.2,
                12,
                2.0,
                border_color,
            );

            let icon = cosmetic.icon();
            draw_text_ex(
                icon,
                x + item_size / 2.0 - 14.0,
                y + item_size / 2.0 + 10.0,
                TextParams {
                    font: ui.font("regular"),
                    font_size: 32,
                    color: if is_equipped {
                        ui.theme.text_primary
                    } else {
                        ui.theme.text_primary
                    },
                    ..Default::default()
                },
            );

            if is_equipped {
                draw_text_ex(
                    "✓",
                    x + item_size - 25.0,
                    y + 20.0,
                    TextParams {
                        font: ui.font("bold"),
                        font_size: 16,
                        color: ui.theme.text_primary,
                        ..Default::default()
                    },
                );
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum DellModel {
    Classic,
    Latitude,
    XPS,
    Precision,
    Inspiron,
    HaliadeEdition,
}

impl DellModel {
    pub fn all() -> Vec<DellModel> {
        vec![
            DellModel::Classic,
            DellModel::Latitude,
            DellModel::XPS,
            DellModel::Precision,
            DellModel::Inspiron,
            DellModel::HaliadeEdition,
        ]
    }

    pub fn name(&self) -> &'static str {
        match self {
            DellModel::Classic => "Dell Classic",
            DellModel::Latitude => "Latitude 7490",
            DellModel::XPS => "XPS 13",
            DellModel::Precision => "Precision 5570",
            DellModel::Inspiron => "Inspiron 15",
            DellModel::HaliadeEdition => "Haliade Edition",
        }
    }

    pub fn asset_name(&self) -> &'static str {
        match self {
            DellModel::Classic => "classic",
            DellModel::Latitude => "latitude",
            DellModel::XPS => "xps",
            DellModel::Precision => "precision",
            DellModel::Inspiron => "inspiron",
            DellModel::HaliadeEdition => "haliade_edition",
        }
    }

    pub fn stats(&self) -> DellStats {
        match self {
            DellModel::Classic => DellStats {
                power: 5,
                speed: 5,
                spin: 5,
            },
            DellModel::Latitude => DellStats {
                power: 6,
                speed: 7,
                spin: 5,
            },
            DellModel::XPS => DellStats {
                power: 7,
                speed: 6,
                spin: 6,
            },
            DellModel::Precision => DellStats {
                power: 8,
                speed: 5,
                spin: 7,
            },
            DellModel::Inspiron => DellStats {
                power: 5,
                speed: 6,
                spin: 8,
            },
            DellModel::HaliadeEdition => DellStats {
                power: 10,
                speed: 10,
                spin: 10,
            },
        }
    }

    pub fn unlock_hint(&self) -> &'static str {
        match self {
            DellModel::Classic => "Starter model",
            DellModel::Latitude => "Reach 50m distance",
            DellModel::XPS => "Score 50,000 in one throw",
            DellModel::Precision => "Defeat BIOS Guardian",
            DellModel::Inspiron => "Complete 100 throws",
            DellModel::HaliadeEdition => "Complete Haliade Installation",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct DellStats {
    pub power: u8,
    pub speed: u8,
    pub spin: u8,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum Equipment {
    CoolingPad,
    SSDUpgrade,
    RAMUpgrade,
    ExternalGPU,
    MechanicalKeyboard,
    TrackpadEnhancer,
    BatteryPack,
    DockingStation,
}

impl Equipment {
    pub fn name(&self) -> &'static str {
        match self {
            Equipment::CoolingPad => "Cooling Pad",
            Equipment::SSDUpgrade => "SSD Upgrade",
            Equipment::RAMUpgrade => "RAM Upgrade",
            Equipment::ExternalGPU => "External GPU",
            Equipment::MechanicalKeyboard => "Mechanical Keyboard",
            Equipment::TrackpadEnhancer => "Trackpad Enhancer",
            Equipment::BatteryPack => "Battery Pack",
            Equipment::DockingStation => "Docking Station",
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            Equipment::CoolingPad => "❄️",
            Equipment::SSDUpgrade => "💾",
            Equipment::RAMUpgrade => "🧠",
            Equipment::ExternalGPU => "🎮",
            Equipment::MechanicalKeyboard => "⌨️",
            Equipment::TrackpadEnhancer => "🖱️",
            Equipment::BatteryPack => "🔋",
            Equipment::DockingStation => "🔌",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            Equipment::CoolingPad => "Reduces thermal throttling during long throws",
            Equipment::SSDUpgrade => "Faster boot and load times",
            Equipment::RAMUpgrade => "More memory for multitasking throws",
            Equipment::ExternalGPU => "Massive graphics boost for particle effects",
            Equipment::MechanicalKeyboard => "Tactile feedback for precise charging",
            Equipment::TrackpadEnhancer => "Smoother aim control",
            Equipment::BatteryPack => "Extended throwing sessions",
            Equipment::DockingStation => "Connect more peripherals",
        }
    }

    pub fn effect_text(&self) -> &'static str {
        match self {
            Equipment::CoolingPad => "Effect: -20% thermal buildup",
            Equipment::SSDUpgrade => "Effect: +15% charge speed",
            Equipment::RAMUpgrade => "Effect: +10% combo duration",
            Equipment::ExternalGPU => "Effect: +50% visual quality",
            Equipment::MechanicalKeyboard => "Effect: +10% accuracy",
            Equipment::TrackpadEnhancer => "Effect: +15% aim stability",
            Equipment::BatteryPack => "Effect: +25% auto-throw duration",
            Equipment::DockingStation => "Effect: Unlocks peripheral slots",
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum Cosmetic {
    HaliadeSticker,
    LinuxSticker,
    RustSticker,
    DuctTape,
    ScratchMarks,
    CustomPaint,
    RGBLighting,
    HolographicSkin,
    GoldenLogo,
    GlitchEffect,
}

impl Cosmetic {
    pub fn name(&self) -> &'static str {
        match self {
            Cosmetic::HaliadeSticker => "Haliade Sticker",
            Cosmetic::LinuxSticker => "Linux Sticker",
            Cosmetic::RustSticker => "Rust Sticker",
            Cosmetic::DuctTape => "Duct Tape",
            Cosmetic::ScratchMarks => "Battle Scars",
            Cosmetic::CustomPaint => "Custom Paint Job",
            Cosmetic::RGBLighting => "RGB Lighting",
            Cosmetic::HolographicSkin => "Holographic Skin",
            Cosmetic::GoldenLogo => "Golden Logo",
            Cosmetic::GlitchEffect => "Glitch Effect",
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            Cosmetic::HaliadeSticker => "🐧",
            Cosmetic::LinuxSticker => "🐧",
            Cosmetic::RustSticker => "🦀",
            Cosmetic::DuctTape => "🩹",
            Cosmetic::ScratchMarks => "⚔️",
            Cosmetic::CustomPaint => "🎨",
            Cosmetic::RGBLighting => "🌈",
            Cosmetic::HolographicSkin => "✨",
            Cosmetic::GoldenLogo => "💰",
            Cosmetic::GlitchEffect => "📺",
        }
    }
}
