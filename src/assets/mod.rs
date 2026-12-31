use macroquad::prelude::*;
use std::collections::HashMap;

pub struct AssetManager {
    textures: HashMap<String, Texture2D>,
    dell_textures: HashMap<String, Texture2D>,
    haliade_textures: HashMap<String, Texture2D>,
}

fn texture_from_bytes(data: &[u8]) -> Option<Texture2D> {
    let image = Image::from_file_with_format(data, None).ok()?;
    let texture = Texture2D::from_image(&image);
    texture.set_filter(FilterMode::Nearest);
    Some(texture)
}

impl AssetManager {
    pub async fn new() -> Self {
        let mut textures = HashMap::new();
        let mut dell_textures = HashMap::new();
        let mut haliade_textures = HashMap::new();

        Self::load_embedded_textures(&mut textures);
        Self::load_dell_assets(&mut dell_textures);
        Self::load_haliade_assets(&mut haliade_textures);

        Self {
            textures,
            dell_textures,
            haliade_textures,
        }
    }

    fn load_embedded_textures(textures: &mut HashMap<String, Texture2D>) {
        let embedded: Vec<(&str, &[u8])> = vec![
            (
                "dell_placeholder",
                include_bytes!("../../assets/sprites/projectiles/dell_placeholder.png"),
            ),
            (
                "particle",
                include_bytes!("../../assets/sprites/projectiles/particle.png"),
            ),
            (
                "spark",
                include_bytes!("../../assets/sprites/projectiles/spark.png"),
            ),
            (
                "smoke",
                include_bytes!("../../assets/sprites/projectiles/smoke.png"),
            ),
            (
                "background_menu",
                include_bytes!("../../assets/backgrounds/menu.png"),
            ),
            (
                "background_gameplay",
                include_bytes!("../../assets/backgrounds/gameplay.png"),
            ),
            (
                "background_boss",
                include_bytes!("../../assets/backgrounds/boss.png"),
            ),
            (
                "background_installation",
                include_bytes!("../../assets/backgrounds/installation.png"),
            ),
            ("ui_panel", include_bytes!("../../assets/ui/panel.png")),
            ("ui_button", include_bytes!("../../assets/ui/button.png")),
            ("ui_slider", include_bytes!("../../assets/ui/slider.png")),
            ("logo", include_bytes!("../../assets/branding/logo.png")),
            (
                "haliade_symbol",
                include_bytes!("../../assets/branding/haliade_symbol.png"),
            ),
        ];

        for (name, data) in embedded {
            if let Some(texture) = texture_from_bytes(data) {
                textures.insert(name.to_string(), texture);
            }
        }
    }

    fn load_dell_assets(dell_textures: &mut HashMap<String, Texture2D>) {
        let models = [
            "main",
            "classic",
            "latitude",
            "xps",
            "precision",
            "inspiron",
            "haliade_edition",
        ];
        for model in models {
            let path = match model {
                "main" => "assets/branding/dell/dell.png",
                _ => &format!("assets/sprites/characters/dell_{}.png", model),
            };
            if let Ok(data) = std::fs::read(path) {
                if let Some(texture) = texture_from_bytes(&data) {
                    dell_textures.insert(model.to_string(), texture);
                }
            }
        }
    }

    fn load_haliade_assets(haliade_textures: &mut HashMap<String, Texture2D>) {
        let assets = [
            "logo",
            "symbol",
            "nacelle",
            "chronos",
            "zeta",
            "subspace",
            "foundation",
        ];
        for asset in assets {
            let path = match asset {
                "logo" => "assets/branding/haliade/haliadesys_logo.png",
                _ => &format!("assets/branding/haliade/{}.png", asset),
            };
            if let Ok(data) = std::fs::read(path) {
                if let Some(texture) = texture_from_bytes(&data) {
                    haliade_textures.insert(asset.to_string(), texture);
                }
            }
        }
    }

    pub fn get(&self, name: &str) -> Option<&Texture2D> {
        self.textures.get(name)
    }

    pub fn get_dell(&self, name: &str) -> Option<&Texture2D> {
        if let Some(t) = self.dell_textures.get(name) {
            return Some(t);
        }
        if let Some(t) = self.textures.get(name) {
            return Some(t);
        }
        self.textures.get("dell_placeholder")
    }

    pub fn get_haliade(&self, name: &str) -> Option<&Texture2D> {
        if let Some(t) = self.haliade_textures.get(name) {
            return Some(t);
        }
        self.textures.get(name)
    }

    pub fn get_or_placeholder(&self, name: &str) -> &Texture2D {
        if let Some(t) = self.textures.get(name) {
            return t;
        }
        if let Some(t) = self.dell_textures.get(name) {
            return t;
        }
        if let Some(t) = self.haliade_textures.get(name) {
            return t;
        }
        self.textures
            .get("dell_placeholder")
            .or_else(|| self.haliade_textures.get("logo"))
            .unwrap()
    }

    pub fn draw_dell(&self, model: &str, pos: Vec2, rotation: f32, scale: f32, color: Color) {
        if let Some(texture) = self.get_dell(model) {
            let params = DrawTextureParams {
                dest_size: Some(Vec2::new(texture.width() * scale, texture.height() * scale)),
                source: None,
                rotation,
                flip_x: false,
                flip_y: false,
                pivot: None,
            };
            draw_texture_ex(texture, pos.x, pos.y, color, params);
        }
    }

    pub fn draw_haliade(&self, name: &str, pos: Vec2, scale: f32, color: Color) {
        if let Some(texture) = self.get_haliade(name) {
            let params = DrawTextureParams {
                dest_size: Some(Vec2::new(texture.width() * scale, texture.height() * scale)),
                source: None,
                rotation: 0.0,
                flip_x: false,
                flip_y: false,
                pivot: None,
            };
            draw_texture_ex(texture, pos.x, pos.y, color, params);
        }
    }
}
