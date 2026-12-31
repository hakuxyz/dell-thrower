use crate::settings::AudioSettings;
use macroquad::audio::{self, PlaySoundParams, Sound};
use macroquad::prelude::*;
use std::collections::HashMap;

pub struct AudioManager {
    sounds: HashMap<String, Sound>,
    music: HashMap<String, Sound>,
    current_music: Option<String>,
    settings: AudioSettings,
    enabled: bool,
}

impl AudioManager {
    pub async fn new(settings: &AudioSettings) -> Self {
        let mut sounds = HashMap::new();
        let mut music = HashMap::new();

        Self::load_sounds(&mut sounds).await;
        Self::load_music(&mut music).await;

        Self {
            sounds,
            music,
            current_music: None,
            settings: settings.clone(),
            enabled: !settings.mute,
        }
    }

    async fn load_sounds(sounds: &mut HashMap<String, Sound>) {
        let sound_files: Vec<(&str, Vec<u8>)> = vec![
            (
                "throw",
                include_bytes!("../../assets/audio/sfx/throw.wav").to_vec(),
            ),
            (
                "impact",
                include_bytes!("../../assets/audio/sfx/impact.wav").to_vec(),
            ),
            (
                "impact_heavy",
                include_bytes!("../../assets/audio/sfx/impact_heavy.wav").to_vec(),
            ),
            (
                "bounce",
                include_bytes!("../../assets/audio/sfx/bounce.wav").to_vec(),
            ),
            (
                "destroy",
                include_bytes!("../../assets/audio/sfx/destroy.wav").to_vec(),
            ),
            (
                "upgrade",
                include_bytes!("../../assets/audio/sfx/upgrade.wav").to_vec(),
            ),
            (
                "coin",
                include_bytes!("../../assets/audio/sfx/coin.wav").to_vec(),
            ),
            (
                "menu_select",
                include_bytes!("../../assets/audio/sfx/menu_select.wav").to_vec(),
            ),
            (
                "menu_navigate",
                include_bytes!("../../assets/audio/sfx/menu_navigate.wav").to_vec(),
            ),
            (
                "boss_roar",
                include_bytes!("../../assets/audio/sfx/boss_roar.wav").to_vec(),
            ),
            (
                "boss_hit",
                include_bytes!("../../assets/audio/sfx/boss_hit.wav").to_vec(),
            ),
            (
                "fan_spin",
                include_bytes!("../../assets/audio/sfx/fan_spin.wav").to_vec(),
            ),
            (
                "error_beep",
                include_bytes!("../../assets/audio/sfx/error_beep.wav").to_vec(),
            ),
            (
                "success_chime",
                include_bytes!("../../assets/audio/sfx/success_chime.wav").to_vec(),
            ),
            (
                "legacy_1",
                include_bytes!("../../assets/audio/sfx/1.wav").to_vec(),
            ),
            (
                "legacy_2",
                include_bytes!("../../assets/audio/sfx/2.wav").to_vec(),
            ),
        ];

        for (name, data) in sound_files {
            if let Ok(sound) = audio::load_sound_from_bytes(&data).await {
                sounds.insert(name.to_string(), sound);
            }
        }
    }

    async fn load_music(music: &mut HashMap<String, Sound>) {
        let music_files: Vec<(&str, Vec<u8>)> = vec![
            (
                "menu",
                include_bytes!("../../assets/audio/music/menu.wav").to_vec(),
            ),
            (
                "gameplay",
                include_bytes!("../../assets/audio/music/gameplay.wav").to_vec(),
            ),
            (
                "boss",
                include_bytes!("../../assets/audio/music/boss.wav").to_vec(),
            ),
            (
                "installation",
                include_bytes!("../../assets/audio/music/installation.wav").to_vec(),
            ),
            (
                "garage",
                include_bytes!("../../assets/audio/music/garage.wav").to_vec(),
            ),
            (
                "victory",
                include_bytes!("../../assets/audio/music/victory.wav").to_vec(),
            ),
        ];

        for (name, data) in music_files {
            if let Ok(track) = audio::load_sound_from_bytes(&data).await {
                music.insert(name.to_string(), track);
            }
        }
    }

    pub fn play_sound(&self, name: &str) {
        if !self.enabled {
            return;
        }
        if let Some(sound) = self.sounds.get(name) {
            audio::play_sound_once(sound);
        }
    }

    pub fn play_sound_with_volume(&self, name: &str, volume: f32) {
        if !self.enabled {
            return;
        }
        if let Some(sound) = self.sounds.get(name) {
            audio::play_sound(
                sound,
                PlaySoundParams {
                    looped: false,
                    volume: volume * self.settings.sfx_volume * self.settings.master_volume,
                },
            );
        }
    }

    pub fn play_music(&mut self, name: &str) {
        if !self.enabled {
            return;
        }
        if self.current_music.as_deref() == Some(name) {
            return;
        }

        if let Some(current) = self.current_music.take() {
            if let Some(music) = self.music.get(&current) {
                audio::stop_sound(music);
            }
        }

        if let Some(music) = self.music.get(name) {
            audio::play_sound(
                music,
                PlaySoundParams {
                    looped: true,
                    volume: self.settings.music_volume * self.settings.master_volume,
                },
            );
            self.current_music = Some(name.to_string());
        }
    }

    pub fn stop_music(&mut self) {
        if let Some(current) = self.current_music.take() {
            if let Some(music) = self.music.get(&current) {
                audio::stop_sound(music);
            }
        }
    }

    pub fn set_master_volume(&mut self, volume: f32) {
        self.settings.master_volume = volume.clamp(0.0, 1.0);
        self.update_music_volume();
    }

    pub fn set_music_volume(&mut self, volume: f32) {
        self.settings.music_volume = volume.clamp(0.0, 1.0);
        self.update_music_volume();
    }

    pub fn set_sfx_volume(&mut self, volume: f32) {
        self.settings.sfx_volume = volume.clamp(0.0, 1.0);
    }

    pub fn set_mute(&mut self, mute: bool) {
        self.enabled = !mute;
        self.settings.mute = mute;
        if mute {
            self.stop_music();
        } else if let Some(current) = self.current_music.clone() {
            self.play_music(&current);
        }
    }

    fn update_music_volume(&self) {
        if let Some(current) = &self.current_music {
            if let Some(music) = self.music.get(current) {
                audio::set_sound_volume(
                    music,
                    self.settings.music_volume * self.settings.master_volume,
                );
            }
        }
    }

    pub fn get_settings(&self) -> &AudioSettings {
        &self.settings
    }
}

#[cfg(test)]
impl AudioManager {
    pub(crate) fn silent_for_tests() -> Self {
        Self {
            sounds: HashMap::new(),
            music: HashMap::new(),
            current_music: None,
            settings: AudioSettings {
                master_volume: 1.0,
                music_volume: 1.0,
                sfx_volume: 1.0,
                mute: true,
            },
            enabled: false,
        }
    }
}
