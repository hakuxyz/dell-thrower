use crate::save::Saveable;
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Settings {
    pub display: DisplaySettings,
    pub audio: AudioSettings,
    pub controls: ControlSettings,
    pub colors: ColorSettings,
    pub accessibility: AccessibilitySettings,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct DisplaySettings {
    pub fullscreen: bool,
    pub vsync: bool,
    pub resolution: Option<(u32, u32)>,
    pub graphics_quality: GraphicsQuality,
    pub screen_shake: bool,
    pub reduced_motion: bool,
    pub ui_scale: f32,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum GraphicsQuality {
    Low,
    Medium,
    High,
    Ultra,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct AudioSettings {
    pub master_volume: f32,
    pub music_volume: f32,
    pub sfx_volume: f32,
    pub mute: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ControlSettings {
    pub throw_key: KeyBinding,
    pub charge_key: KeyBinding,
    pub menu_key: KeyBinding,
    pub pause_key: KeyBinding,
    pub mouse_sensitivity: f32,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct KeyBinding {
    pub key: Option<String>,
    pub mouse_button: Option<String>,
}

impl KeyBinding {
    pub fn key_code(&self) -> Option<KeyCode> {
        match self.key.as_deref() {
            Some("Space") => Some(KeyCode::Space),
            Some("Apostrophe") => Some(KeyCode::Apostrophe),
            Some("Comma") => Some(KeyCode::Comma),
            Some("Minus") => Some(KeyCode::Minus),
            Some("Period") => Some(KeyCode::Period),
            Some("Slash") => Some(KeyCode::Slash),
            Some("Key0") => Some(KeyCode::Key0),
            Some("Key1") => Some(KeyCode::Key1),
            Some("Key2") => Some(KeyCode::Key2),
            Some("Key3") => Some(KeyCode::Key3),
            Some("Key4") => Some(KeyCode::Key4),
            Some("Key5") => Some(KeyCode::Key5),
            Some("Key6") => Some(KeyCode::Key6),
            Some("Key7") => Some(KeyCode::Key7),
            Some("Key8") => Some(KeyCode::Key8),
            Some("Key9") => Some(KeyCode::Key9),
            Some("Semicolon") => Some(KeyCode::Semicolon),
            Some("Equal") => Some(KeyCode::Equal),
            Some("A") => Some(KeyCode::A),
            Some("B") => Some(KeyCode::B),
            Some("C") => Some(KeyCode::C),
            Some("D") => Some(KeyCode::D),
            Some("E") => Some(KeyCode::E),
            Some("F") => Some(KeyCode::F),
            Some("G") => Some(KeyCode::G),
            Some("H") => Some(KeyCode::H),
            Some("I") => Some(KeyCode::I),
            Some("J") => Some(KeyCode::J),
            Some("K") => Some(KeyCode::K),
            Some("L") => Some(KeyCode::L),
            Some("M") => Some(KeyCode::M),
            Some("N") => Some(KeyCode::N),
            Some("O") => Some(KeyCode::O),
            Some("P") => Some(KeyCode::P),
            Some("Q") => Some(KeyCode::Q),
            Some("R") => Some(KeyCode::R),
            Some("S") => Some(KeyCode::S),
            Some("T") => Some(KeyCode::T),
            Some("U") => Some(KeyCode::U),
            Some("V") => Some(KeyCode::V),
            Some("W") => Some(KeyCode::W),
            Some("X") => Some(KeyCode::X),
            Some("Y") => Some(KeyCode::Y),
            Some("Z") => Some(KeyCode::Z),
            Some("LeftBracket") => Some(KeyCode::LeftBracket),
            Some("Backslash") => Some(KeyCode::Backslash),
            Some("RightBracket") => Some(KeyCode::RightBracket),
            Some("GraveAccent") => Some(KeyCode::GraveAccent),
            Some("World1") => Some(KeyCode::World1),
            Some("World2") => Some(KeyCode::World2),
            Some("Escape") => Some(KeyCode::Escape),
            Some("Enter") => Some(KeyCode::Enter),
            Some("Tab") => Some(KeyCode::Tab),
            Some("Backspace") => Some(KeyCode::Backspace),
            Some("Insert") => Some(KeyCode::Insert),
            Some("Delete") => Some(KeyCode::Delete),
            Some("Right") => Some(KeyCode::Right),
            Some("Left") => Some(KeyCode::Left),
            Some("Down") => Some(KeyCode::Down),
            Some("Up") => Some(KeyCode::Up),
            Some("PageUp") => Some(KeyCode::PageUp),
            Some("PageDown") => Some(KeyCode::PageDown),
            Some("Home") => Some(KeyCode::Home),
            Some("End") => Some(KeyCode::End),
            Some("CapsLock") => Some(KeyCode::CapsLock),
            Some("ScrollLock") => Some(KeyCode::ScrollLock),
            Some("NumLock") => Some(KeyCode::NumLock),
            Some("PrintScreen") => Some(KeyCode::PrintScreen),
            Some("Pause") => Some(KeyCode::Pause),
            Some("F1") => Some(KeyCode::F1),
            Some("F2") => Some(KeyCode::F2),
            Some("F3") => Some(KeyCode::F3),
            Some("F4") => Some(KeyCode::F4),
            Some("F5") => Some(KeyCode::F5),
            Some("F6") => Some(KeyCode::F6),
            Some("F7") => Some(KeyCode::F7),
            Some("F8") => Some(KeyCode::F8),
            Some("F9") => Some(KeyCode::F9),
            Some("F10") => Some(KeyCode::F10),
            Some("F11") => Some(KeyCode::F11),
            Some("F12") => Some(KeyCode::F12),
            Some("F13") => Some(KeyCode::F13),
            Some("F14") => Some(KeyCode::F14),
            Some("F15") => Some(KeyCode::F15),
            Some("F16") => Some(KeyCode::F16),
            Some("F17") => Some(KeyCode::F17),
            Some("F18") => Some(KeyCode::F18),
            Some("F19") => Some(KeyCode::F19),
            Some("F20") => Some(KeyCode::F20),
            Some("F21") => Some(KeyCode::F21),
            Some("F22") => Some(KeyCode::F22),
            Some("F23") => Some(KeyCode::F23),
            Some("F24") => Some(KeyCode::F24),
            Some("F25") => Some(KeyCode::F25),
            Some("Kp0") => Some(KeyCode::Kp0),
            Some("Kp1") => Some(KeyCode::Kp1),
            Some("Kp2") => Some(KeyCode::Kp2),
            Some("Kp3") => Some(KeyCode::Kp3),
            Some("Kp4") => Some(KeyCode::Kp4),
            Some("Kp5") => Some(KeyCode::Kp5),
            Some("Kp6") => Some(KeyCode::Kp6),
            Some("Kp7") => Some(KeyCode::Kp7),
            Some("Kp8") => Some(KeyCode::Kp8),
            Some("Kp9") => Some(KeyCode::Kp9),
            Some("KpDecimal") => Some(KeyCode::KpDecimal),
            Some("KpDivide") => Some(KeyCode::KpDivide),
            Some("KpMultiply") => Some(KeyCode::KpMultiply),
            Some("KpSubtract") => Some(KeyCode::KpSubtract),
            Some("KpAdd") => Some(KeyCode::KpAdd),
            Some("KpEnter") => Some(KeyCode::KpEnter),
            Some("KpEqual") => Some(KeyCode::KpEqual),
            Some("LeftShift") => Some(KeyCode::LeftShift),
            Some("LeftControl") => Some(KeyCode::LeftControl),
            Some("LeftAlt") => Some(KeyCode::LeftAlt),
            Some("LeftSuper") => Some(KeyCode::LeftSuper),
            Some("RightShift") => Some(KeyCode::RightShift),
            Some("RightControl") => Some(KeyCode::RightControl),
            Some("RightAlt") => Some(KeyCode::RightAlt),
            Some("RightSuper") => Some(KeyCode::RightSuper),
            Some("Menu") => Some(KeyCode::Menu),
            Some("Back") => Some(KeyCode::Back),
            Some("Unknown") => Some(KeyCode::Unknown),
            _ => None,
        }
    }

    pub fn mouse_button(&self) -> Option<MouseButton> {
        match self.mouse_button.as_deref() {
            Some("Left") => Some(MouseButton::Left),
            Some("Middle") => Some(MouseButton::Middle),
            Some("Right") => Some(MouseButton::Right),
            _ => None,
        }
    }

    pub fn down(&self) -> bool {
        self.key_code().is_some_and(is_key_down)
            || self.mouse_button().is_some_and(is_mouse_button_down)
    }

    pub fn pressed(&self) -> bool {
        self.key_code().is_some_and(is_key_pressed)
            || self.mouse_button().is_some_and(is_mouse_button_pressed)
    }

    pub fn released(&self) -> bool {
        self.key_code().is_some_and(is_key_released)
            || self.mouse_button().is_some_and(is_mouse_button_released)
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ColorSettings {
    pub preset: ColorPalette,
    pub custom: CustomColors,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum ColorPalette {
    Haliade,
    Cyan,
    Purple,
    Red,
    Orange,
    Green,
    Blue,
    Rose,
    Amber,
    Custom,
}

impl ColorPalette {
    pub fn all() -> &'static [ColorPalette] {
        &[
            ColorPalette::Haliade,
            ColorPalette::Cyan,
            ColorPalette::Purple,
            ColorPalette::Red,
            ColorPalette::Orange,
            ColorPalette::Green,
            ColorPalette::Blue,
            ColorPalette::Rose,
            ColorPalette::Amber,
            ColorPalette::Custom,
        ]
    }

    pub fn name(&self) -> &'static str {
        match self {
            ColorPalette::Haliade => "Haliade",
            ColorPalette::Cyan => "Cyan",
            ColorPalette::Purple => "Purple",
            ColorPalette::Red => "Red",
            ColorPalette::Orange => "Orange",
            ColorPalette::Green => "Green",
            ColorPalette::Blue => "Blue",
            ColorPalette::Rose => "Rose",
            ColorPalette::Amber => "Amber",
            ColorPalette::Custom => "Custom",
        }
    }

    pub fn colors(&self) -> (Color, Color) {
        match self {
            ColorPalette::Haliade => (
                Color::new(0.0, 0.65, 0.95, 1.0),
                Color::new(0.45, 0.25, 0.85, 1.0),
            ),
            ColorPalette::Cyan => (
                Color::new(0.0, 0.85, 0.85, 1.0),
                Color::new(0.0, 0.65, 0.95, 1.0),
            ),
            ColorPalette::Purple => (
                Color::new(0.65, 0.35, 0.95, 1.0),
                Color::new(0.45, 0.25, 0.85, 1.0),
            ),
            ColorPalette::Red => (
                Color::new(0.95, 0.30, 0.35, 1.0),
                Color::new(0.85, 0.20, 0.45, 1.0),
            ),
            ColorPalette::Orange => (
                Color::new(0.95, 0.60, 0.15, 1.0),
                Color::new(0.85, 0.45, 0.10, 1.0),
            ),
            ColorPalette::Green => (
                Color::new(0.25, 0.80, 0.40, 1.0),
                Color::new(0.20, 0.65, 0.35, 1.0),
            ),
            ColorPalette::Blue => (
                Color::new(0.30, 0.55, 0.95, 1.0),
                Color::new(0.20, 0.40, 0.85, 1.0),
            ),
            ColorPalette::Rose => (
                Color::new(0.95, 0.40, 0.60, 1.0),
                Color::new(0.85, 0.30, 0.50, 1.0),
            ),
            ColorPalette::Amber => (
                Color::new(0.95, 0.70, 0.15, 1.0),
                Color::new(0.85, 0.55, 0.10, 1.0),
            ),
            ColorPalette::Custom => (
                Color::new(0.0, 0.65, 0.95, 1.0),
                Color::new(0.45, 0.25, 0.85, 1.0),
            ),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CustomColors {
    pub primary: ColorData,
    pub secondary: ColorData,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ColorData {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl From<Color> for ColorData {
    fn from(c: Color) -> Self {
        Self {
            r: c.r,
            g: c.g,
            b: c.b,
            a: c.a,
        }
    }
}

impl From<ColorData> for Color {
    fn from(d: ColorData) -> Self {
        Color::new(d.r, d.g, d.b, d.a)
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct AccessibilitySettings {
    pub reduced_motion: bool,
    pub screen_shake: bool,
    pub flashing_reduction: bool,
    pub ui_scale: f32,
    pub high_contrast: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            display: DisplaySettings {
                fullscreen: false,
                vsync: true,
                resolution: None,
                graphics_quality: GraphicsQuality::High,
                screen_shake: true,
                reduced_motion: false,
                ui_scale: 1.0,
            },
            audio: AudioSettings {
                master_volume: 0.8,
                music_volume: 0.6,
                sfx_volume: 0.8,
                mute: false,
            },
            controls: ControlSettings {
                throw_key: KeyBinding {
                    key: Some("Space".to_string()),
                    mouse_button: Some("Left".to_string()),
                },
                charge_key: KeyBinding {
                    key: Some("LeftShift".to_string()),
                    mouse_button: None,
                },
                menu_key: KeyBinding {
                    key: Some("Escape".to_string()),
                    mouse_button: None,
                },
                pause_key: KeyBinding {
                    key: Some("P".to_string()),
                    mouse_button: None,
                },
                mouse_sensitivity: 1.0,
            },
            colors: ColorSettings {
                preset: ColorPalette::Haliade,
                custom: CustomColors {
                    primary: ColorData::from(Color::new(0.0, 0.65, 0.95, 1.0)),
                    secondary: ColorData::from(Color::new(0.45, 0.25, 0.85, 1.0)),
                },
            },
            accessibility: AccessibilitySettings {
                reduced_motion: false,
                screen_shake: true,
                flashing_reduction: false,
                ui_scale: 1.0,
                high_contrast: false,
            },
        }
    }
}

impl Settings {
    pub async fn load() -> Self {
        let path = Self::config_path();
        if path.exists() {
            if let Ok(data) = std::fs::read_to_string(&path) {
                if let Ok(settings) = serde_json::from_str(&data) {
                    return settings;
                }
            }
        }
        Self::default()
    }

    pub async fn save(&self) {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).ok();
        }
        if let Ok(data) = serde_json::to_string_pretty(self) {
            std::fs::write(&path, data).ok();
        }
    }

    fn config_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("dell-thrower-2")
            .join("settings.json")
    }

    pub fn get_accent_colors(&self) -> (Color, Color) {
        if self.colors.preset == ColorPalette::Custom {
            (
                self.colors.custom.primary.clone().into(),
                self.colors.custom.secondary.clone().into(),
            )
        } else {
            self.colors.preset.colors()
        }
    }

    pub fn set_preset(&mut self, preset: ColorPalette) {
        self.colors.preset = preset;
        if preset != ColorPalette::Custom {
            let (primary, secondary) = preset.colors();
            self.colors.custom.primary = primary.into();
            self.colors.custom.secondary = secondary.into();
        }
    }

    pub fn set_custom_primary(&mut self, color: Color) {
        self.colors.custom.primary = color.into();
        self.colors.preset = ColorPalette::Custom;
    }

    pub fn set_custom_secondary(&mut self, color: Color) {
        self.colors.custom.secondary = color.into();
        self.colors.preset = ColorPalette::Custom;
    }

    pub fn reset_colors(&mut self) {
        self.colors = ColorSettings::default();
    }
}

impl Default for ColorSettings {
    fn default() -> Self {
        Self {
            preset: ColorPalette::Haliade,
            custom: CustomColors {
                primary: ColorData::from(Color::new(0.0, 0.65, 0.95, 1.0)),
                secondary: ColorData::from(Color::new(0.45, 0.25, 0.85, 1.0)),
            },
        }
    }
}

impl Saveable for Settings {
    fn save_path() -> PathBuf {
        Self::config_path()
    }
}
