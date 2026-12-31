use crate::assets::AssetManager;
use crate::settings::Settings;
use macroquad::prelude::*;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Theme {
    pub background: Color,
    pub surface: Color,
    pub surface_elevated: Color,
    pub primary: Color,
    pub primary_hover: Color,
    pub primary_pressed: Color,
    pub secondary: Color,
    pub secondary_hover: Color,
    pub accent: Color,
    pub accent_hover: Color,
    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_disabled: Color,
    pub border: Color,
    pub border_focus: Color,
    pub success: Color,
    pub warning: Color,
    pub error: Color,
    pub overlay: Color,
    pub shadow: Color,
}

impl Theme {
    pub fn from_settings(settings: &Settings) -> Self {
        let (primary, secondary) = settings.get_accent_colors();
        let primary_hover = lighten(primary, 0.15);
        let primary_pressed = darken(primary, 0.1);
        let secondary_hover = lighten(secondary, 0.15);

        Self {
            background: Color::new(0.06, 0.06, 0.07, 1.0),
            surface: Color::new(0.10, 0.10, 0.12, 1.0),
            surface_elevated: Color::new(0.14, 0.14, 0.16, 1.0),
            primary,
            primary_hover,
            primary_pressed,
            secondary,
            secondary_hover,
            accent: primary,
            accent_hover: primary_hover,
            text_primary: Color::new(0.95, 0.95, 0.96, 1.0),
            text_secondary: Color::new(0.70, 0.70, 0.72, 1.0),
            text_disabled: Color::new(0.45, 0.45, 0.48, 1.0),
            border: Color::new(0.20, 0.20, 0.22, 1.0),
            border_focus: primary,
            success: Color::new(0.25, 0.75, 0.45, 1.0),
            warning: Color::new(0.95, 0.75, 0.20, 1.0),
            error: Color::new(0.90, 0.35, 0.35, 1.0),
            overlay: Color::new(0.0, 0.0, 0.0, 0.6),
            shadow: Color::new(0.0, 0.0, 0.0, 0.4),
        }
    }

    pub fn haliade_default() -> Self {
        let primary = Color::new(0.0, 0.65, 0.95, 1.0);
        let secondary = Color::new(0.45, 0.25, 0.85, 1.0);
        Self::from_colors(primary, secondary)
    }

    fn from_colors(primary: Color, secondary: Color) -> Self {
        let primary_hover = lighten(primary, 0.15);
        let primary_pressed = darken(primary, 0.1);
        let secondary_hover = lighten(secondary, 0.15);

        Self {
            background: Color::new(0.06, 0.06, 0.07, 1.0),
            surface: Color::new(0.10, 0.10, 0.12, 1.0),
            surface_elevated: Color::new(0.14, 0.14, 0.16, 1.0),
            primary,
            primary_hover,
            primary_pressed,
            secondary,
            secondary_hover,
            accent: primary,
            accent_hover: primary_hover,
            text_primary: Color::new(0.95, 0.95, 0.96, 1.0),
            text_secondary: Color::new(0.70, 0.70, 0.72, 1.0),
            text_disabled: Color::new(0.45, 0.45, 0.48, 1.0),
            border: Color::new(0.20, 0.20, 0.22, 1.0),
            border_focus: primary,
            success: Color::new(0.25, 0.75, 0.45, 1.0),
            warning: Color::new(0.95, 0.75, 0.20, 1.0),
            error: Color::new(0.90, 0.35, 0.35, 1.0),
            overlay: Color::new(0.0, 0.0, 0.0, 0.6),
            shadow: Color::new(0.0, 0.0, 0.0, 0.4),
        }
    }
}

fn lighten(c: Color, amount: f32) -> Color {
    Color::new(
        (c.r + amount).min(1.0),
        (c.g + amount).min(1.0),
        (c.b + amount).min(1.0),
        c.a,
    )
}

fn darken(c: Color, amount: f32) -> Color {
    Color::new(
        (c.r - amount).max(0.0),
        (c.g - amount).max(0.0),
        (c.b - amount).max(0.0),
        c.a,
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonState {
    Normal,
    Hover,
    Pressed,
    Disabled,
    Focused,
}

#[derive(Debug, Clone)]
pub struct Button {
    pub rect: Rect,
    pub label: String,
    pub state: ButtonState,
    pub enabled: bool,
    pub icon: Option<String>,
    pub style: ButtonStyle,
    pub animation: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonStyle {
    Primary,
    Secondary,
    Ghost,
    Danger,
    Icon,
    Disabled,
}

impl Button {
    pub fn new(rect: Rect, label: impl Into<String>) -> Self {
        Self {
            rect,
            label: label.into(),
            state: ButtonState::Normal,
            enabled: true,
            icon: None,
            style: ButtonStyle::Primary,
            animation: 0.0,
        }
    }

    pub fn secondary(mut self) -> Self {
        self.style = ButtonStyle::Secondary;
        self
    }

    pub fn ghost(mut self) -> Self {
        self.style = ButtonStyle::Ghost;
        self
    }

    pub fn danger(mut self) -> Self {
        self.style = ButtonStyle::Danger;
        self
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self.style = ButtonStyle::Icon;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.enabled = !disabled;
        self
    }

    pub fn update(&mut self, dt: f32, mouse_pos: Vec2) -> bool {
        let was_hovered = self.state == ButtonState::Hover || self.state == ButtonState::Pressed;
        let is_hovered = self.enabled && self.rect.contains(mouse_pos);

        if !self.enabled {
            self.state = ButtonState::Disabled;
            self.animation = (self.animation - dt * 8.0).max(0.0);
        } else if is_mouse_button_down(MouseButton::Left) && is_hovered {
            self.state = ButtonState::Pressed;
            self.animation = (self.animation + dt * 12.0).min(1.0);
        } else if is_hovered {
            self.state = ButtonState::Hover;
            self.animation = (self.animation + dt * 8.0).min(1.0);
        } else {
            self.state = ButtonState::Normal;
            self.animation = (self.animation - dt * 8.0).max(0.0);
        }

        was_hovered
            && self.state == ButtonState::Hover
            && is_mouse_button_released(MouseButton::Left)
    }

    pub fn draw(&self, theme: &Theme, font: Option<&Font>, font_size: f32) {
        let (bg, border, text) = match (self.style, self.state) {
            (ButtonStyle::Disabled, _) => (theme.surface, theme.border, theme.text_disabled),
            (ButtonStyle::Primary, ButtonState::Disabled) => {
                (theme.surface, theme.border, theme.text_disabled)
            }
            (ButtonStyle::Primary, ButtonState::Pressed) => {
                (theme.primary_pressed, theme.primary, theme.text_primary)
            }
            (ButtonStyle::Primary, ButtonState::Hover) => {
                (theme.primary_hover, theme.primary, theme.text_primary)
            }
            (ButtonStyle::Primary, _) => (theme.primary, theme.primary, theme.text_primary),

            (ButtonStyle::Secondary, ButtonState::Disabled) => {
                (theme.surface, theme.border, theme.text_disabled)
            }
            (ButtonStyle::Secondary, ButtonState::Pressed) => {
                (theme.secondary, theme.secondary, theme.text_primary)
            }
            (ButtonStyle::Secondary, ButtonState::Hover) => {
                (theme.secondary_hover, theme.secondary, theme.text_primary)
            }
            (ButtonStyle::Secondary, _) => {
                (theme.surface_elevated, theme.secondary, theme.text_primary)
            }

            (ButtonStyle::Ghost, ButtonState::Disabled) => (
                Color::new(0.0, 0.0, 0.0, 0.0),
                Color::new(0.0, 0.0, 0.0, 0.0),
                theme.text_disabled,
            ),
            (ButtonStyle::Ghost, ButtonState::Pressed) => {
                (theme.primary, theme.primary, theme.text_primary)
            }
            (ButtonStyle::Ghost, ButtonState::Hover) => (
                Color::new(theme.primary.r, theme.primary.g, theme.primary.b, 0.15),
                theme.primary,
                theme.text_primary,
            ),
            (ButtonStyle::Ghost, _) => (
                Color::new(0.0, 0.0, 0.0, 0.0),
                Color::new(0.0, 0.0, 0.0, 0.0),
                theme.text_secondary,
            ),

            (ButtonStyle::Danger, ButtonState::Disabled) => {
                (theme.surface, theme.border, theme.text_disabled)
            }
            (ButtonStyle::Danger, ButtonState::Pressed) => {
                (theme.error, theme.error, theme.text_primary)
            }
            (ButtonStyle::Danger, ButtonState::Hover) => (
                Color::new(theme.error.r, theme.error.g, theme.error.b, 0.8),
                theme.error,
                theme.text_primary,
            ),
            (ButtonStyle::Danger, _) => (theme.surface_elevated, theme.error, theme.error),

            (ButtonStyle::Icon, ButtonState::Disabled) => {
                (theme.surface, theme.border, theme.text_disabled)
            }
            (ButtonStyle::Icon, ButtonState::Pressed) => {
                (theme.primary_pressed, theme.primary, theme.text_primary)
            }
            (ButtonStyle::Icon, ButtonState::Hover) => {
                (theme.primary_hover, theme.primary, theme.text_primary)
            }
            (ButtonStyle::Icon, _) => (theme.surface_elevated, theme.border, theme.text_primary),
        };

        let scale = 1.0 - self.animation * 0.02;
        let scaled_rect = Rect::new(
            self.rect.x + self.rect.w * (1.0 - scale) / 2.0,
            self.rect.y + self.rect.h * (1.0 - scale) / 2.0,
            self.rect.w * scale,
            self.rect.h * scale,
        );

        draw_rectangle_rounded(scaled_rect, 0.3, 8, bg);
        draw_rectangle_rounded_lines(scaled_rect, 0.3, 8, 2.0, border);

        let label = if let Some(icon) = &self.icon {
            format!("{} {}", icon, self.label)
        } else {
            self.label.clone()
        };

        let text_dims = measure_text(&label, font, font_size as u16, 1.0);
        let text_x = scaled_rect.center().x - text_dims.width / 2.0;
        let text_y = scaled_rect.center().y + text_dims.height / 2.0 - text_dims.offset_y;
        draw_text_ex(
            &label,
            text_x,
            text_y,
            TextParams {
                font,
                font_size: font_size as u16,
                color: text,
                font_scale: 1.0,
                font_scale_aspect: 1.0,
                rotation: 0.0,
            },
        );
    }
}

#[derive(Debug, Clone)]
pub struct Slider {
    pub rect: Rect,
    pub value: f32,
    pub min: f32,
    pub max: f32,
    pub label: String,
    pub dragging: bool,
    pub show_value: bool,
}

impl Slider {
    pub fn new(rect: Rect, label: impl Into<String>, min: f32, max: f32, value: f32) -> Self {
        Self {
            rect,
            label: label.into(),
            min,
            max,
            value: value.clamp(min, max),
            dragging: false,
            show_value: true,
        }
    }

    pub fn update(&mut self, _dt: f32, mouse_pos: Vec2) -> bool {
        let handle_rect = self.handle_rect();
        let handle_hovered = handle_rect.contains(mouse_pos);

        if is_mouse_button_down(MouseButton::Left) && (handle_hovered || self.dragging) {
            if self.rect.contains(mouse_pos) || self.dragging {
                self.dragging = true;
                let t = ((mouse_pos.x - self.rect.x) / self.rect.w).clamp(0.0, 1.0);
                self.value = self.min + t * (self.max - self.min);
                return true;
            }
        } else {
            self.dragging = false;
        }
        false
    }

    fn handle_rect(&self) -> Rect {
        let t = (self.value - self.min) / (self.max - self.min);
        let handle_x = self.rect.x + t * self.rect.w - 8.0;
        Rect::new(handle_x, self.rect.y - 6.0, 16.0, self.rect.h + 12.0)
    }

    pub fn draw(&self, theme: &Theme, font: Option<&Font>, font_size: f32) {
        let _label_dims = measure_text(&self.label, font, font_size as u16, 1.0);
        draw_text_ex(
            &self.label,
            self.rect.x,
            self.rect.y - 8.0,
            TextParams {
                font,
                font_size: font_size as u16,
                color: theme.text_primary,
                ..Default::default()
            },
        );

        draw_rectangle(
            self.rect.x,
            self.rect.center().y - 2.0,
            self.rect.w,
            4.0,
            theme.surface,
        );
        draw_rectangle_rounded(
            Rect::new(self.rect.x, self.rect.center().y - 2.0, self.rect.w, 4.0),
            0.5,
            4,
            theme.surface,
        );

        let t = (self.value - self.min) / (self.max - self.min);
        let fill_w = self.rect.w * t;
        draw_rectangle_rounded(
            Rect::new(self.rect.x, self.rect.center().y - 2.0, fill_w, 4.0),
            0.5,
            4,
            theme.primary,
        );

        let handle_x = self.rect.x + fill_w - 8.0;
        draw_circle(handle_x + 8.0, self.rect.center().y, 10.0, theme.primary);
        draw_circle(handle_x + 8.0, self.rect.center().y, 6.0, theme.background);

        if self.show_value {
            let val_text = format!("{:.0}%", self.value * 100.0);
            let val_dims = measure_text(&val_text, font, (font_size - 2.0) as u16, 1.0);
            draw_text_ex(
                &val_text,
                self.rect.x + self.rect.w + 12.0,
                self.rect.center().y + val_dims.height / 2.0,
                TextParams {
                    font,
                    font_size: (font_size - 2.0) as u16,
                    color: theme.text_secondary,
                    ..Default::default()
                },
            );
        }
    }
}

#[derive(Debug, Clone)]
pub struct Checkbox {
    pub rect: Rect,
    pub label: String,
    pub checked: bool,
    pub animation: f32,
}

impl Checkbox {
    pub fn new(rect: Rect, label: impl Into<String>, checked: bool) -> Self {
        Self {
            rect,
            label: label.into(),
            checked,
            animation: if checked { 1.0 } else { 0.0 },
        }
    }

    pub fn update(&mut self, dt: f32, mouse_pos: Vec2) -> bool {
        let target = if self.checked { 1.0 } else { 0.0 };
        self.animation += (target - self.animation) * dt * 12.0;

        let clicked = self.rect.contains(mouse_pos) && is_mouse_button_released(MouseButton::Left);
        if clicked {
            self.checked = !self.checked;
        }
        clicked
    }

    pub fn draw(&self, theme: &Theme, font: Option<&Font>, font_size: f32) {
        let box_size = 20.0;
        let box_rect = Rect::new(
            self.rect.x,
            self.rect.center().y - box_size / 2.0,
            box_size,
            box_size,
        );

        let bg = if self.animation > 0.5 {
            theme.primary
        } else {
            theme.surface
        };
        let border = if self.animation > 0.5 {
            theme.primary
        } else {
            theme.border
        };

        draw_rectangle_rounded(box_rect, 0.2, 6, bg);
        draw_rectangle_rounded_lines(box_rect, 0.2, 6, 2.0, border);

        if self.animation > 0.0 {
            let check_size = box_size * 0.6 * self.animation;
            let cx = box_rect.center().x;
            let cy = box_rect.center().y;
            draw_line(
                cx - check_size * 0.4,
                cy,
                cx - check_size * 0.1,
                cy + check_size * 0.3,
                2.5,
                theme.text_primary,
            );
            draw_line(
                cx - check_size * 0.1,
                cy + check_size * 0.3,
                cx + check_size * 0.4,
                cy - check_size * 0.3,
                2.5,
                theme.text_primary,
            );
        }

        let label_x = box_rect.right() + 10.0;
        draw_text_ex(
            &self.label,
            label_x,
            self.rect.center().y + 5.0,
            TextParams {
                font,
                font_size: font_size as u16,
                color: theme.text_primary,
                ..Default::default()
            },
        );
    }
}

#[derive(Debug, Clone)]
pub struct ColorPicker {
    pub rect: Rect,
    pub color: Color,
    pub open: bool,
    pub hue: f32,
    pub saturation: f32,
    pub value: f32,
}

impl ColorPicker {
    pub fn new(rect: Rect, color: Color) -> Self {
        let (h, s, v) = rgb_to_hsv(color.r, color.g, color.b);
        Self {
            rect,
            color,
            open: false,
            hue: h,
            saturation: s,
            value: v,
        }
    }

    pub fn update(&mut self, _dt: f32, mouse_pos: Vec2) -> bool {
        let clicked_main =
            self.rect.contains(mouse_pos) && is_mouse_button_released(MouseButton::Left);
        if clicked_main {
            self.open = !self.open;
            return true;
        }

        if self.open {
            let picker_rect = Rect::new(self.rect.x, self.rect.bottom() + 4.0, 200.0, 200.0);
            if picker_rect.contains(mouse_pos) && is_mouse_button_down(MouseButton::Left) {
                let rel_x = (mouse_pos.x - picker_rect.x) / picker_rect.w;
                let rel_y = (mouse_pos.y - picker_rect.y) / picker_rect.h;
                self.saturation = rel_x.clamp(0.0, 1.0);
                self.value = 1.0 - rel_y.clamp(0.0, 1.0);
                self.update_color();
                return true;
            }

            let hue_rect = Rect::new(
                picker_rect.x,
                picker_rect.bottom() + 8.0,
                picker_rect.w,
                16.0,
            );
            if hue_rect.contains(mouse_pos) && is_mouse_button_down(MouseButton::Left) {
                self.hue = (mouse_pos.x - hue_rect.x) / hue_rect.w;
                self.update_color();
                return true;
            }

            if is_mouse_button_released(MouseButton::Left)
                && !picker_rect.contains(mouse_pos)
                && !hue_rect.contains(mouse_pos)
            {
                self.open = false;
            }
        }

        false
    }

    fn update_color(&mut self) {
        self.color = hsv_to_rgb(self.hue, self.saturation, self.value);
    }

    pub fn draw(&self, theme: &Theme, _font: Option<&Font>, _font_size: f32) {
        draw_rectangle_rounded(self.rect, 0.2, 6, self.color);
        draw_rectangle_rounded_lines(self.rect, 0.2, 6, 2.0, theme.border);

        if self.open {
            let picker_rect = Rect::new(self.rect.x, self.rect.bottom() + 4.0, 200.0, 200.0);
            draw_rectangle_rounded(picker_rect, 0.1, 8, theme.surface_elevated);
            draw_rectangle_rounded_lines(picker_rect, 0.1, 8, 1.0, theme.border);

            for x in 0..200 {
                for y in 0..200 {
                    let s = x as f32 / 200.0;
                    let v = 1.0 - y as f32 / 200.0;
                    let c = hsv_to_rgb(self.hue, s, v);
                    draw_rectangle(
                        picker_rect.x + x as f32,
                        picker_rect.y + y as f32,
                        1.0,
                        1.0,
                        c,
                    );
                }
            }

            let cursor_x = picker_rect.x + self.saturation * picker_rect.w;
            let cursor_y = picker_rect.y + (1.0 - self.value) * picker_rect.h;
            draw_circle_lines(cursor_x, cursor_y, 8.0, 2.0, Color::new(1.0, 1.0, 1.0, 1.0));
            draw_circle_lines(cursor_x, cursor_y, 6.0, 2.0, Color::new(0.0, 0.0, 0.0, 1.0));

            let hue_rect = Rect::new(
                picker_rect.x,
                picker_rect.bottom() + 8.0,
                picker_rect.w,
                16.0,
            );
            draw_rectangle_rounded(hue_rect, 0.5, 8, theme.surface);
            for x in 0..200 {
                let h = x as f32 / 200.0;
                let c = hsv_to_rgb(h, 1.0, 1.0);
                draw_rectangle(hue_rect.x + x as f32, hue_rect.y, 1.0, hue_rect.h, c);
            }
            let hue_cursor_x = hue_rect.x + self.hue * hue_rect.w;
            draw_rectangle(
                hue_cursor_x - 2.0,
                hue_rect.y - 2.0,
                4.0,
                hue_rect.h + 4.0,
                Color::new(1.0, 1.0, 1.0, 1.0),
            );
        }
    }
}

fn rgb_to_hsv(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;

    let h = if delta == 0.0 {
        0.0
    } else if max == r {
        ((g - b) / delta).rem_euclid(6.0) / 6.0
    } else if max == g {
        ((b - r) / delta + 2.0) / 6.0
    } else {
        ((r - g) / delta + 4.0) / 6.0
    };

    let s = if max == 0.0 { 0.0 } else { delta / max };
    let v = max;
    (h, s, v)
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> Color {
    let c = v * s;
    let x = c * (1.0 - ((h * 6.0) % 2.0 - 1.0).abs());
    let m = v - c;

    let (r, g, b) = match (h * 6.0) as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };

    Color::new(r + m, g + m, b + m, 1.0)
}

pub struct UiManager {
    pub theme: Theme,
    pub fonts: HashMap<String, Font>,
    pub font_regular: Font,
    pub font_bold: Font,
    pub tooltips: Vec<Tooltip>,
    screen_shake: f32,
    screen_shake_timer: f32,
}

#[derive(Debug, Clone)]
struct Tooltip {
    text: String,
    pos: Vec2,
    timer: f32,
}

impl UiManager {
    pub async fn new(_assets: &AssetManager, settings: &Settings) -> Self {
        let font_regular =
            load_ttf_font_from_bytes(include_bytes!("../../assets/fonts/Inter-Regular.ttf"))
                .unwrap_or_else(|_| Font::default());
        let font_bold =
            load_ttf_font_from_bytes(include_bytes!("../../assets/fonts/Inter-Bold.ttf"))
                .unwrap_or_else(|_| Font::default());
        let font_mono = load_ttf_font_from_bytes(include_bytes!(
            "../../assets/fonts/JetBrainsMono-Regular.ttf"
        ))
        .unwrap_or_else(|_| Font::default());

        let mut fonts = HashMap::new();
        fonts.insert("regular".to_string(), font_regular.clone());
        fonts.insert("bold".to_string(), font_bold.clone());
        fonts.insert("mono".to_string(), font_mono.clone());

        Self {
            theme: Theme::from_settings(settings),
            fonts,
            font_regular,
            font_bold,
            tooltips: Vec::new(),
            screen_shake: 0.0,
            screen_shake_timer: 0.0,
        }
    }

    pub fn update(&mut self, dt: f32) {
        if self.screen_shake_timer > 0.0 {
            self.screen_shake_timer -= dt;
            self.screen_shake = self.screen_shake_timer * 8.0;
        } else {
            self.screen_shake = 0.0;
        }

        self.tooltips.retain_mut(|t| {
            t.timer -= dt;
            t.timer > 0.0
        });
    }

    pub fn update_settings(
        &mut self,
        _dt: f32,
        settings: &mut Settings,
        _audio: &mut crate::audio::AudioManager,
        _assets: &mut AssetManager,
    ) -> bool {
        self.theme = Theme::from_settings(settings);
        false
    }

    pub fn should_return_from_settings(&self) -> bool {
        is_key_pressed(KeyCode::Escape)
    }

    pub fn update_credits(&mut self, _dt: f32) -> bool {
        is_key_pressed(KeyCode::Escape) || is_mouse_button_released(MouseButton::Left)
    }

    pub fn draw_settings(&self, _assets: &AssetManager, _settings: &Settings) {
        let center = Vec2::new(screen_width() / 2.0, screen_height() / 2.0);
        let panel_w = 600.0;
        let panel_h = 700.0;
        let panel_rect = Rect::new(
            center.x - panel_w / 2.0,
            center.y - panel_h / 2.0,
            panel_w,
            panel_h,
        );

        draw_rectangle_rounded(panel_rect, 0.05, 16, self.theme.surface);
        draw_rectangle_rounded_lines(panel_rect, 0.05, 16, 2.0, self.theme.border);

        let title = "SETTINGS";
        let title_dims = measure_text(title, Some(&self.font_bold), 32, 1.0);
        draw_text_ex(
            title,
            panel_rect.center().x - title_dims.width / 2.0,
            panel_rect.y + 50.0,
            TextParams {
                font: Some(&self.font_bold),
                font_size: 32,
                color: self.theme.text_primary,
                ..Default::default()
            },
        );

        let tabs = ["Display", "Audio", "Controls", "Colors", "Accessibility"];
        let tab_w = panel_w / tabs.len() as f32;
        for (i, tab) in tabs.iter().enumerate() {
            let tab_rect = Rect::new(
                panel_rect.x + i as f32 * tab_w,
                panel_rect.y + 80.0,
                tab_w,
                40.0,
            );
            let is_active = false;
            let bg = if is_active {
                self.theme.primary
            } else {
                Color::new(0.0, 0.0, 0.0, 0.0)
            };
            let text_color = if is_active {
                self.theme.text_primary
            } else {
                self.theme.text_secondary
            };
            draw_rectangle_rounded(tab_rect, 0.3, 8, bg);
            let tab_dims = measure_text(tab, Some(&self.font_regular), 16, 1.0);
            draw_text_ex(
                tab,
                tab_rect.center().x - tab_dims.width / 2.0,
                tab_rect.center().y + tab_dims.height / 2.0,
                TextParams {
                    font: Some(&self.font_regular),
                    font_size: 16,
                    color: text_color,
                    ..Default::default()
                },
            );
        }

        let content_y = panel_rect.y + 140.0;
        let mut y = content_y;

        let draw_section = |y: &mut f32, title: &str, ui: &UiManager, panel_rect: Rect| {
            let title_dims = measure_text(title, Some(&ui.font_bold), 18, 1.0);
            draw_text_ex(
                title,
                panel_rect.x + 30.0,
                *y + title_dims.height,
                TextParams {
                    font: Some(&ui.font_bold),
                    font_size: 18,
                    color: ui.theme.text_primary,
                    ..Default::default()
                },
            );
            *y += 35.0;
        };

        draw_section(&mut y, "DISPLAY", self, panel_rect);
        y += 200.0;
        draw_section(&mut y, "AUDIO", self, panel_rect);
        y += 150.0;
        draw_section(&mut y, "CONTROLS", self, panel_rect);
        y += 150.0;
        draw_section(&mut y, "COLORS", self, panel_rect);
        y += 200.0;
        draw_section(&mut y, "ACCESSIBILITY", self, panel_rect);

        let back_btn = Button::new(
            Rect::new(
                panel_rect.center().x - 100.0,
                panel_rect.bottom() - 60.0,
                200.0,
                40.0,
            ),
            "BACK",
        )
        .secondary();
        back_btn.draw(&self.theme, Some(&self.font_bold), 18.0);
    }

    pub fn draw_credits(&self, _assets: &AssetManager) {
        let center = Vec2::new(screen_width() / 2.0, screen_height() / 2.0);
        let lines = [
            "Dell Thrower 2",
            "",
            "Created by hakuxyz",
            "",
            "HaliadeSYS by Gretagen",
            "https://github.com/gretagen/HaliadeSYS",
            "",
            "Built with Rust + Macroquad",
            "",
            "Special thanks to the Haliade community",
            "",
            "Press any key to return",
        ];

        for (i, line) in lines.iter().enumerate() {
            let font = if i == 0 {
                &self.font_bold
            } else {
                &self.font_regular
            };
            let size = if i == 0 { 28 } else { 16 };
            let color = if i == 0 {
                self.theme.primary
            } else {
                self.theme.text_secondary
            };
            let dims = measure_text(line, Some(font), size, 1.0);
            draw_text_ex(
                line,
                center.x - dims.width / 2.0,
                center.y - 200.0 + i as f32 * 35.0,
                TextParams {
                    font: Some(font),
                    font_size: size,
                    color,
                    ..Default::default()
                },
            );
        }
    }

    pub fn show_tooltip(&mut self, text: &str, pos: Vec2) {
        self.tooltips.push(Tooltip {
            text: text.to_string(),
            pos,
            timer: 3.0,
        });
    }

    pub fn draw_tooltips(&self) {
        for tooltip in &self.tooltips {
            let dims = measure_text(&tooltip.text, Some(&self.font_regular), 14, 1.0);
            let pad = 8.0;
            let bg_rect = Rect::new(
                tooltip.pos.x - pad,
                tooltip.pos.y - pad,
                dims.width + pad * 2.0,
                dims.height + pad * 2.0,
            );
            draw_rectangle_rounded(bg_rect, 0.2, 6, self.theme.surface_elevated);
            draw_rectangle_rounded_lines(bg_rect, 0.2, 6, 1.0, self.theme.border);
            draw_text_ex(
                &tooltip.text,
                tooltip.pos.x,
                tooltip.pos.y + dims.height,
                TextParams {
                    font: Some(&self.font_regular),
                    font_size: 14,
                    color: self.theme.text_primary,
                    ..Default::default()
                },
            );
        }
    }

    pub fn trigger_screen_shake(&mut self, intensity: f32) {
        self.screen_shake_timer = intensity.max(self.screen_shake_timer);
    }

    pub fn get_screen_shake_offset(&self) -> Vec2 {
        if self.screen_shake > 0.0 {
            Vec2::new(
                (rand::gen_range(-1.0, 1.0) * self.screen_shake) as f32,
                (rand::gen_range(-1.0, 1.0) * self.screen_shake) as f32,
            )
        } else {
            Vec2::ZERO
        }
    }

    pub fn font(&self, name: &str) -> Option<&Font> {
        self.fonts.get(name)
    }
}

pub fn draw_rectangle_rounded(rect: Rect, _roundness: f32, _segments: u32, color: Color) {
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, color);
}

pub fn draw_rectangle_rounded_lines(
    rect: Rect,
    _roundness: f32,
    _segments: u32,
    thickness: f32,
    color: Color,
) {
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, thickness, color);
}
