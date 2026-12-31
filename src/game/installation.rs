use macroquad::prelude::*;
use serde::{Deserialize, Serialize};

fn mouse_pos() -> Vec2 {
    Vec2::new(mouse_position().0, mouse_position().1)
}
use crate::assets::AssetManager;
use crate::audio::AudioManager;
use crate::save::SaveData;
use crate::settings::Settings;
use crate::ui::{draw_rectangle_rounded, draw_rectangle_rounded_lines, Button, Slider, UiManager};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallationStep {
    NotStarted,
    DellBoot,
    BiosEntry,
    InstallationMedia,
    DiskSelection,
    Partitioning,
    Installation,
    Configuration,
    FirstBoot,
    DellIncident,
    BiosGuardianIntro,
    Complete,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InstallationPhase {
    NotStarted,
    Complete,
}

pub struct InstallationMission {
    current_step: InstallationStep,
    step_progress: f32,
    step_timer: f32,
    animation_timer: f32,
    messages: Vec<InstallMessage>,
    message_index: usize,
    message_timer: f32,
    typing_effect: f32,
    show_skip: bool,
    skip_button: Button,
    next_button: Button,
    partition_slider: Slider,
    config_options: Vec<ConfigOption>,
    selected_config: usize,
    dell_incident_phase: DellIncidentPhase,
    incident_timer: f32,
    transition_to_boss: bool,
    return_to_menu: bool,
    glitch_intensity: f32,
}

#[derive(Debug, Clone)]
struct InstallMessage {
    text: String,
    speaker: &'static str,
    color: Color,
    delay: f32,
    auto_advance: bool,
}

#[derive(Debug, Clone)]
struct ConfigOption {
    label: String,
    description: String,
    value: String,
    options: Vec<String>,
    selected: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DellIncidentPhase {
    FansSpin,
    DisplayFlicker,
    FirmwareErrors,
    Overheat,
    HardwareWarnings,
    ScreenDistortion,
    PartsShaking,
    BootLoop,
    Complete,
}

impl InstallationMission {
    pub fn new() -> Self {
        let skip_button =
            Button::new(Rect::new(screen_width() - 140.0, 20.0, 120.0, 40.0), "SKIP").ghost();
        let next_button = Button::new(
            Rect::new(
                screen_width() / 2.0 - 100.0,
                screen_height() - 100.0,
                200.0,
                50.0,
            ),
            "CONTINUE",
        );
        let partition_slider = Slider::new(
            Rect::new(
                screen_width() / 2.0 - 200.0,
                screen_height() / 2.0,
                400.0,
                20.0,
            ),
            "Root Partition Size",
            0.3,
            0.9,
            0.6,
        );

        let config_options = vec![
            ConfigOption {
                label: "Hostname".to_string(),
                description: "System hostname".to_string(),
                value: "haliade".to_string(),
                options: vec![
                    "haliade".to_string(),
                    "dell-thrower".to_string(),
                    "localhost".to_string(),
                ],
                selected: 0,
            },
            ConfigOption {
                label: "Timezone".to_string(),
                description: "System timezone".to_string(),
                value: "UTC".to_string(),
                options: vec![
                    "UTC".to_string(),
                    "Europe/Paris".to_string(),
                    "America/New_York".to_string(),
                    "Asia/Tokyo".to_string(),
                ],
                selected: 0,
            },
            ConfigOption {
                label: "Init System".to_string(),
                description: "Init system to use".to_string(),
                value: "openrc".to_string(),
                options: vec![
                    "openrc".to_string(),
                    "runit".to_string(),
                    "dinit".to_string(),
                    "systemd".to_string(),
                    "shepherd".to_string(),
                ],
                selected: 0,
            },
            ConfigOption {
                label: "Bootloader".to_string(),
                description: "Bootloader configuration".to_string(),
                value: "limine".to_string(),
                options: vec![
                    "limine".to_string(),
                    "grub".to_string(),
                    "systemd-boot".to_string(),
                ],
                selected: 0,
            },
            ConfigOption {
                label: "Packages".to_string(),
                description: "Base packages to install".to_string(),
                value: "minimal".to_string(),
                options: vec![
                    "minimal".to_string(),
                    "desktop".to_string(),
                    "server".to_string(),
                    "developer".to_string(),
                ],
                selected: 1,
            },
        ];

        Self {
            current_step: InstallationStep::NotStarted,
            step_progress: 0.0,
            step_timer: 0.0,
            animation_timer: 0.0,
            messages: Vec::new(),
            message_index: 0,
            message_timer: 0.0,
            typing_effect: 0.0,
            show_skip: true,
            skip_button,
            next_button,
            partition_slider,
            config_options,
            selected_config: 0,
            dell_incident_phase: DellIncidentPhase::FansSpin,
            incident_timer: 0.0,
            transition_to_boss: false,
            return_to_menu: false,
            glitch_intensity: 0.0,
        }
    }

    pub fn update(
        &mut self,
        dt: f32,
        audio: &mut AudioManager,
        save_data: &mut SaveData,
        settings: &Settings,
    ) {
        self.animation_timer += dt;

        if self.show_skip {
            self.skip_button.rect = Rect::new(screen_width() - 140.0, 20.0, 120.0, 40.0);
            if self.skip_button.update(dt, mouse_pos()) {
                self.complete_installation(save_data);
                return;
            }
        }

        match self.current_step {
            InstallationStep::NotStarted => {
                self.start_installation(audio);
            }
            InstallationStep::DellBoot => self.update_dell_boot(dt, audio),
            InstallationStep::BiosEntry => self.update_bios_entry(dt, audio, settings),
            InstallationStep::InstallationMedia => {
                self.update_installation_media(dt, audio, settings)
            }
            InstallationStep::DiskSelection => self.update_disk_selection(dt, audio, settings),
            InstallationStep::Partitioning => self.update_partitioning(dt, audio, settings),
            InstallationStep::Installation => self.update_installation(dt, audio, settings),
            InstallationStep::Configuration => self.update_configuration(dt, audio, settings),
            InstallationStep::FirstBoot => self.update_first_boot(dt, audio, settings),
            InstallationStep::DellIncident => {
                self.update_dell_incident(dt, audio, save_data, settings)
            }
            InstallationStep::BiosGuardianIntro => {
                self.update_bios_guardian_intro(dt, audio, settings)
            }
            InstallationStep::Complete => {}
        }

        self.update_messages(dt);
    }

    fn start_installation(&mut self, audio: &mut AudioManager) {
        self.current_step = InstallationStep::DellBoot;
        self.step_progress = 0.0;
        self.step_timer = 0.0;
        self.setup_dell_boot_messages();
        audio.play_sound("menu_select");
    }

    fn setup_dell_boot_messages(&mut self) {
        self.messages = vec![
            InstallMessage {
                text: "Dell BIOS v1.2.3".to_string(),
                speaker: "SYSTEM",
                color: Color::new(0.6, 0.6, 0.7, 1.0),
                delay: 0.5,
                auto_advance: true,
            },
            InstallMessage {
                text: "Memory test... OK".to_string(),
                speaker: "SYSTEM",
                color: Color::new(0.5, 0.8, 0.5, 1.0),
                delay: 0.3,
                auto_advance: true,
            },
            InstallMessage {
                text: "CPU: Intel Core i7-8650U".to_string(),
                speaker: "SYSTEM",
                color: Color::new(0.6, 0.6, 0.7, 1.0),
                delay: 0.3,
                auto_advance: true,
            },
            InstallMessage {
                text: "Storage: 256GB NVMe".to_string(),
                speaker: "SYSTEM",
                color: Color::new(0.6, 0.6, 0.7, 1.0),
                delay: 0.3,
                auto_advance: true,
            },
            InstallMessage {
                text: "Press F2 for Setup, F12 for Boot Menu".to_string(),
                speaker: "SYSTEM",
                color: Color::new(0.8, 0.8, 0.5, 1.0),
                delay: 2.0,
                auto_advance: false,
            },
        ];
        self.message_index = 0;
        self.message_timer = 0.0;
    }

    fn update_dell_boot(&mut self, dt: f32, audio: &mut AudioManager) {
        self.step_timer += dt;

        if self.step_timer > 3.0 && self.message_index < self.messages.len() - 1 {
            self.advance_message(audio);
        }

        if self.step_timer > 5.0 {
            self.current_step = InstallationStep::BiosEntry;
            self.step_timer = 0.0;
            self.setup_bios_messages();
        }
    }

    fn setup_bios_messages(&mut self) {
        self.messages = vec![
            InstallMessage {
                text: "Entering BIOS Setup Utility...".to_string(),
                speaker: "SYSTEM",
                color: Color::new(0.5, 0.7, 1.0, 1.0),
                delay: 1.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "Boot Priority: USB > NVMe > Network".to_string(),
                speaker: "BIOS",
                color: Color::new(0.6, 0.9, 0.6, 1.0),
                delay: 1.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "Secure Boot: Disabled".to_string(),
                speaker: "BIOS",
                color: Color::new(1.0, 0.6, 0.6, 1.0),
                delay: 1.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "UEFI Mode: Enabled".to_string(),
                speaker: "BIOS",
                color: Color::new(0.6, 0.9, 0.6, 1.0),
                delay: 1.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "Saving changes and booting from USB...".to_string(),
                speaker: "BIOS",
                color: Color::new(0.8, 0.8, 0.5, 1.0),
                delay: 1.5,
                auto_advance: true,
            },
        ];
        self.message_index = 0;
        self.message_timer = 0.0;
    }

    fn update_bios_entry(&mut self, dt: f32, audio: &mut AudioManager, settings: &Settings) {
        if self.message_index < self.messages.len() {
            self.update_message_timing(dt, audio, settings);
        } else {
            self.current_step = InstallationStep::InstallationMedia;
            self.step_timer = 0.0;
            self.setup_media_messages();
        }
    }

    fn setup_media_messages(&mut self) {
        self.messages = vec![
            InstallMessage {
                text: "HaliadeSYS Live Environment".to_string(),
                speaker: "LIMINE",
                color: Color::new(0.0, 0.7, 1.0, 1.0),
                delay: 1.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "Welcome to HaliadeSYS 1.0 (Savonius)".to_string(),
                speaker: "LIMINE",
                color: Color::new(0.5, 0.9, 0.5, 1.0),
                delay: 1.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "Select installation media: HaliadeSYS USB".to_string(),
                speaker: "INSTALLER",
                color: Color::new(0.8, 0.8, 0.5, 1.0),
                delay: 1.5,
                auto_advance: false,
            },
        ];
        self.message_index = 0;
        self.message_timer = 0.0;
    }

    fn update_installation_media(
        &mut self,
        dt: f32,
        audio: &mut AudioManager,
        settings: &Settings,
    ) {
        if self.message_index < self.messages.len() {
            self.update_message_timing(dt, audio, settings);
        } else if is_mouse_button_released(MouseButton::Left)
            || settings.controls.throw_key.pressed()
        {
            self.current_step = InstallationStep::DiskSelection;
            self.step_timer = 0.0;
            self.setup_disk_messages();
        }
    }

    fn setup_disk_messages(&mut self) {
        self.messages = vec![
            InstallMessage {
                text: "Detected disks:".to_string(),
                speaker: "INSTALLER",
                color: Color::new(0.8, 0.8, 0.5, 1.0),
                delay: 0.5,
                auto_advance: true,
            },
            InstallMessage {
                text: "/dev/nvme0n1 - 256GB Dell NVMe".to_string(),
                speaker: "INSTALLER",
                color: Color::new(0.6, 0.6, 0.7, 1.0),
                delay: 0.5,
                auto_advance: true,
            },
            InstallMessage {
                text: "Select target disk: /dev/nvme0n1".to_string(),
                speaker: "INSTALLER",
                color: Color::new(0.8, 0.8, 0.5, 1.0),
                delay: 1.5,
                auto_advance: false,
            },
        ];
        self.message_index = 0;
        self.message_timer = 0.0;
    }

    fn update_disk_selection(&mut self, dt: f32, audio: &mut AudioManager, settings: &Settings) {
        if self.message_index < self.messages.len() {
            self.update_message_timing(dt, audio, settings);
        } else if is_mouse_button_released(MouseButton::Left)
            || settings.controls.throw_key.pressed()
        {
            self.current_step = InstallationStep::Partitioning;
            self.step_timer = 0.0;
            self.setup_partition_messages();
        }
    }

    fn setup_partition_messages(&mut self) {
        self.messages = vec![
            InstallMessage {
                text: "Partitioning /dev/nvme0n1".to_string(),
                speaker: "CFDISK",
                color: Color::new(0.5, 0.7, 1.0, 1.0),
                delay: 1.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "Creating EFI System Partition (1.5GB)...".to_string(),
                speaker: "CFDISK",
                color: Color::new(0.6, 0.9, 0.6, 1.0),
                delay: 1.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "Creating Root Partition (remaining)...".to_string(),
                speaker: "CFDISK",
                color: Color::new(0.6, 0.9, 0.6, 1.0),
                delay: 1.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "Adjust root partition size if needed".to_string(),
                speaker: "CFDISK",
                color: Color::new(0.8, 0.8, 0.5, 1.0),
                delay: 2.0,
                auto_advance: false,
            },
        ];
        self.message_index = 0;
        self.message_timer = 0.0;
    }

    fn update_partitioning(&mut self, dt: f32, audio: &mut AudioManager, settings: &Settings) {
        if self.message_index < self.messages.len() - 1 {
            self.update_message_timing(dt, audio, settings);
        } else {
            self.partition_slider.rect = Rect::new(
                screen_width() / 2.0 - 200.0,
                screen_height() / 2.0 + 50.0,
                400.0,
                20.0,
            );
            self.partition_slider.update(dt, mouse_pos());

            if is_mouse_button_released(MouseButton::Left) || settings.controls.throw_key.pressed()
            {
                self.current_step = InstallationStep::Installation;
                self.step_timer = 0.0;
                self.setup_installation_messages();
            }
        }
    }

    fn setup_installation_messages(&mut self) {
        self.messages = vec![
            InstallMessage {
                text: "Running zstrappa --uefi /dev/nvme0n1p2 /dev/nvme0n1p1".to_string(),
                speaker: "ZSTRAPPA",
                color: Color::new(0.0, 0.7, 1.0, 1.0),
                delay: 1.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "Converting root to BTRFS...".to_string(),
                speaker: "ZSTRAPPA",
                color: Color::new(0.6, 0.9, 0.6, 1.0),
                delay: 1.5,
                auto_advance: true,
            },
            InstallMessage {
                text: "Converting boot to FAT32...".to_string(),
                speaker: "ZSTRAPPA",
                color: Color::new(0.6, 0.9, 0.6, 1.0),
                delay: 1.5,
                auto_advance: true,
            },
            InstallMessage {
                text: "Bootstrapping HaliadeSYS...".to_string(),
                speaker: "ZSTRAPPA",
                color: Color::new(0.5, 0.7, 1.0, 1.0),
                delay: 1.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "Copying system files...".to_string(),
                speaker: "ZSTRAPPA",
                color: Color::new(0.6, 0.9, 0.6, 1.0),
                delay: 2.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "Installing bootloader (Limine)...".to_string(),
                speaker: "ZSTRAPPA",
                color: Color::new(0.6, 0.9, 0.6, 1.0),
                delay: 1.5,
                auto_advance: true,
            },
            InstallMessage {
                text: "Adding firmware boot entry...".to_string(),
                speaker: "ZSTRAPPA",
                color: Color::new(0.6, 0.9, 0.6, 1.0),
                delay: 1.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "Installation complete! Rebooting...".to_string(),
                speaker: "ZSTRAPPA",
                color: Color::new(0.0, 1.0, 0.5, 1.0),
                delay: 2.0,
                auto_advance: true,
            },
        ];
        self.message_index = 0;
        self.message_timer = 0.0;
        self.step_progress = 0.0;
    }

    fn update_installation(&mut self, dt: f32, audio: &mut AudioManager, settings: &Settings) {
        self.step_progress += dt / 15.0;

        if self.message_index < self.messages.len() {
            self.update_message_timing(dt, audio, settings);
        } else if self.step_progress >= 1.0 {
            self.current_step = InstallationStep::Configuration;
            self.step_timer = 0.0;
            self.setup_config_messages();
        }
    }

    fn setup_config_messages(&mut self) {
        self.messages = vec![
            InstallMessage {
                text: "HaliadeSYS Configuration (Nacelle)".to_string(),
                speaker: "NACELLE",
                color: Color::new(0.5, 0.3, 1.0, 1.0),
                delay: 1.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "System Nacelle: Configuring hostname, timezone, init...".to_string(),
                speaker: "NACELLE",
                color: Color::new(0.6, 0.9, 0.6, 1.0),
                delay: 1.5,
                auto_advance: true,
            },
            InstallMessage {
                text: "House Nacelle: Deploying dotfiles and scripts...".to_string(),
                speaker: "NACELLE",
                color: Color::new(0.6, 0.9, 0.6, 1.0),
                delay: 1.5,
                auto_advance: true,
            },
            InstallMessage {
                text: "ZETA: Installing base packages...".to_string(),
                speaker: "ZETA",
                color: Color::new(0.8, 0.6, 1.0, 1.0),
                delay: 2.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "Chronos: Creating initial generation...".to_string(),
                speaker: "CHRONOS",
                color: Color::new(1.0, 0.8, 0.3, 1.0),
                delay: 1.5,
                auto_advance: true,
            },
            InstallMessage {
                text: "Configuration complete. Generating system generation 1.".to_string(),
                speaker: "NACELLE",
                color: Color::new(0.0, 1.0, 0.5, 1.0),
                delay: 2.0,
                auto_advance: true,
            },
        ];
        self.message_index = 0;
        self.message_timer = 0.0;
    }

    fn update_configuration(&mut self, dt: f32, audio: &mut AudioManager, settings: &Settings) {
        if self.message_index < self.messages.len() - 1 {
            self.update_message_timing(dt, audio, settings);
        } else {
            self.current_step = InstallationStep::FirstBoot;
            self.step_timer = 0.0;
            self.setup_first_boot_messages();
        }
    }

    fn setup_first_boot_messages(&mut self) {
        self.messages = vec![
            InstallMessage {
                text: "Limine Bootloader v7.x".to_string(),
                speaker: "LIMINE",
                color: Color::new(0.6, 0.6, 0.7, 1.0),
                delay: 0.5,
                auto_advance: true,
            },
            InstallMessage {
                text: "Booting HaliadeSYS 1.0 (Savonius)...".to_string(),
                speaker: "LIMINE",
                color: Color::new(0.0, 0.8, 1.0, 1.0),
                delay: 1.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "OpenRC 0.52 starting...".to_string(),
                speaker: "INIT",
                color: Color::new(0.6, 0.9, 0.6, 1.0),
                delay: 1.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "Mounting filesystems... OK".to_string(),
                speaker: "INIT",
                color: Color::new(0.5, 0.8, 0.5, 1.0),
                delay: 0.5,
                auto_advance: true,
            },
            InstallMessage {
                text: "Starting services... OK".to_string(),
                speaker: "INIT",
                color: Color::new(0.5, 0.8, 0.5, 1.0),
                delay: 0.5,
                auto_advance: true,
            },
            InstallMessage {
                text: "HaliadeSYS login:".to_string(),
                speaker: "SYSTEM",
                color: Color::new(0.0, 1.0, 0.5, 1.0),
                delay: 2.0,
                auto_advance: false,
            },
        ];
        self.message_index = 0;
        self.message_timer = 0.0;
    }

    fn update_first_boot(&mut self, dt: f32, audio: &mut AudioManager, settings: &Settings) {
        if self.message_index < self.messages.len() {
            self.update_message_timing(dt, audio, settings);
        } else {
            self.step_timer += dt;
            if self.step_timer > 3.0 {
                self.current_step = InstallationStep::DellIncident;
                self.step_timer = 0.0;
                self.incident_timer = 0.0;
                self.dell_incident_phase = DellIncidentPhase::FansSpin;
                self.glitch_intensity = 0.0;
                self.setup_dell_incident_messages();
                audio.play_sound("fan_spin");
            }
        }
    }

    fn setup_dell_incident_messages(&mut self) {
        self.messages = vec![
            InstallMessage {
                text: "Installing HaliadeSYS... SUCCESS".to_string(),
                speaker: "INSTALLER",
                color: Color::new(0.0, 1.0, 0.5, 1.0),
                delay: 1.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "Checking hardware compatibility...".to_string(),
                speaker: "SYSTEM",
                color: Color::new(0.8, 0.8, 0.5, 1.0),
                delay: 1.5,
                auto_advance: true,
            },
            InstallMessage {
                text: "Dell detected.".to_string(),
                speaker: "SYSTEM",
                color: Color::new(1.0, 0.6, 0.6, 1.0),
                delay: 1.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "Unfortunately, Dell detected Dell.".to_string(),
                speaker: "SYSTEM",
                color: Color::new(1.0, 0.3, 0.3, 1.0),
                delay: 2.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "Entering emergency mode...".to_string(),
                speaker: "SYSTEM",
                color: Color::new(1.0, 0.5, 0.0, 1.0),
                delay: 1.5,
                auto_advance: true,
            },
        ];
        self.message_index = 0;
        self.message_timer = 0.0;
    }

    fn update_dell_incident(
        &mut self,
        dt: f32,
        audio: &mut AudioManager,
        _save_data: &mut SaveData,
        settings: &Settings,
    ) {
        self.incident_timer += dt;
        self.glitch_intensity = (self.incident_timer / 15.0).min(1.0);

        if self.message_index < self.messages.len() {
            self.update_message_timing(dt, audio, settings);
        }

        match self.dell_incident_phase {
            DellIncidentPhase::FansSpin => {
                if self.incident_timer > 2.0 {
                    self.dell_incident_phase = DellIncidentPhase::DisplayFlicker;
                    audio.play_sound("error_beep");
                }
            }
            DellIncidentPhase::DisplayFlicker => {
                if self.incident_timer > 4.0 {
                    self.dell_incident_phase = DellIncidentPhase::FirmwareErrors;
                }
            }
            DellIncidentPhase::FirmwareErrors => {
                if self.incident_timer > 6.0 {
                    self.dell_incident_phase = DellIncidentPhase::Overheat;
                    audio.play_sound("fan_spin");
                }
            }
            DellIncidentPhase::Overheat => {
                if self.incident_timer > 8.0 {
                    self.dell_incident_phase = DellIncidentPhase::HardwareWarnings;
                }
            }
            DellIncidentPhase::HardwareWarnings => {
                if self.incident_timer > 10.0 {
                    self.dell_incident_phase = DellIncidentPhase::ScreenDistortion;
                }
            }
            DellIncidentPhase::ScreenDistortion => {
                if self.incident_timer > 12.0 {
                    self.dell_incident_phase = DellIncidentPhase::PartsShaking;
                }
            }
            DellIncidentPhase::PartsShaking => {
                if self.incident_timer > 14.0 {
                    self.dell_incident_phase = DellIncidentPhase::BootLoop;
                }
            }
            DellIncidentPhase::BootLoop => {
                if self.incident_timer > 16.0 {
                    self.dell_incident_phase = DellIncidentPhase::Complete;
                    self.current_step = InstallationStep::BiosGuardianIntro;
                    self.step_timer = 0.0;
                    self.setup_bios_guardian_messages();
                    audio.play_sound("boss_roar");
                }
            }
            DellIncidentPhase::Complete => {}
        }
    }

    fn setup_bios_guardian_messages(&mut self) {
        self.messages = vec![
            InstallMessage {
                text: "BIOS GUARDIAN ACTIVATED".to_string(),
                speaker: "???",
                color: Color::new(1.0, 0.0, 0.2, 1.0),
                delay: 2.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "Unauthorized operating system detected.".to_string(),
                speaker: "BIOS GUARDIAN",
                color: Color::new(1.0, 0.3, 0.3, 1.0),
                delay: 2.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "Initiating firmware lockdown protocol.".to_string(),
                speaker: "BIOS GUARDIAN",
                color: Color::new(1.0, 0.3, 0.3, 1.0),
                delay: 2.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "Prepare for thermal termination.".to_string(),
                speaker: "BIOS GUARDIAN",
                color: Color::new(1.0, 0.0, 0.0, 1.0),
                delay: 2.0,
                auto_advance: false,
            },
        ];
        self.message_index = 0;
        self.message_timer = 0.0;
    }

    fn update_bios_guardian_intro(
        &mut self,
        dt: f32,
        audio: &mut AudioManager,
        settings: &Settings,
    ) {
        if self.message_index < self.messages.len() {
            self.update_message_timing(dt, audio, settings);
        } else if is_mouse_button_released(MouseButton::Left)
            || settings.controls.throw_key.pressed()
        {
            self.transition_to_boss = true;
        }
    }

    fn update_message_timing(&mut self, dt: f32, audio: &mut AudioManager, settings: &Settings) {
        if self.message_index >= self.messages.len() {
            return;
        }

        let msg = &self.messages[self.message_index];
        self.message_timer += dt;

        if self.message_timer > msg.delay && msg.auto_advance {
            self.advance_message(audio);
        } else if !msg.auto_advance
            && self.message_timer > 0.3
            && (settings.controls.throw_key.released()
                || is_mouse_button_released(MouseButton::Left))
        {
            // manual messages wait for the player to confirm
            self.advance_message(audio);
        }
    }

    fn advance_message(&mut self, audio: &mut AudioManager) {
        self.message_index += 1;
        self.message_timer = 0.0;
        self.typing_effect = 0.0;
        if self.message_index < self.messages.len() {
            audio.play_sound("menu_navigate");
        }
    }

    fn update_messages(&mut self, dt: f32) {
        if self.message_index < self.messages.len() {
            let _msg = &self.messages[self.message_index];
            self.typing_effect += dt * 30.0;
        }
    }

    fn complete_installation(&mut self, save_data: &mut SaveData) {
        save_data.set_installation_complete();
        self.current_step = InstallationStep::Complete;
        self.transition_to_boss = true;
    }

    pub fn should_transition_to_boss(&self) -> bool {
        self.transition_to_boss
    }

    pub fn should_return(&self) -> bool {
        self.return_to_menu
    }

    pub fn draw(&self, assets: &AssetManager, ui: &UiManager) {
        let glitch = self.glitch_intensity;

        match self.current_step {
            InstallationStep::DellBoot => self.draw_dell_boot(assets, ui, glitch),
            InstallationStep::BiosEntry => self.draw_bios_entry(assets, ui, glitch),
            InstallationStep::InstallationMedia => self.draw_installation_media(assets, ui, glitch),
            InstallationStep::DiskSelection => self.draw_disk_selection(assets, ui, glitch),
            InstallationStep::Partitioning => self.draw_partitioning(assets, ui, glitch),
            InstallationStep::Installation => self.draw_installation(assets, ui, glitch),
            InstallationStep::Configuration => self.draw_configuration(assets, ui, glitch),
            InstallationStep::FirstBoot => self.draw_first_boot(assets, ui, glitch),
            InstallationStep::DellIncident => self.draw_dell_incident(assets, ui, glitch),
            InstallationStep::BiosGuardianIntro => {
                self.draw_bios_guardian_intro(assets, ui, glitch)
            }
            InstallationStep::Complete => self.draw_complete(assets, ui),
            _ => self.draw_dell_boot(assets, ui, glitch),
        }

        if self.show_skip {
            self.skip_button.draw(&ui.theme, ui.font("bold"), 14.0);
        }
    }

    fn draw_dell_boot(&self, assets: &AssetManager, ui: &UiManager, glitch: f32) {
        self.draw_message_log(ui, glitch);
        self.draw_dell_logo(assets, ui, glitch);
    }

    fn draw_bios_entry(&self, assets: &AssetManager, ui: &UiManager, glitch: f32) {
        self.draw_message_log(ui, glitch);
        self.draw_bios_ui(assets, ui, glitch);
    }

    fn draw_installation_media(&self, assets: &AssetManager, ui: &UiManager, glitch: f32) {
        self.draw_message_log(ui, glitch);
        assets.draw_haliade(
            "logo",
            Vec2::new(screen_width() / 2.0, screen_height() / 2.0 - 50.0),
            2.0,
            ui.theme.primary,
        );
    }

    fn draw_disk_selection(&self, assets: &AssetManager, ui: &UiManager, glitch: f32) {
        self.draw_message_log(ui, glitch);
        self.draw_disk_ui(assets, ui, glitch);
    }

    fn draw_partitioning(&self, _assets: &AssetManager, ui: &UiManager, glitch: f32) {
        self.draw_message_log(ui, glitch);
        self.partition_slider
            .draw(&ui.theme, ui.font("regular"), 16.0);
    }

    fn draw_installation(&self, _assets: &AssetManager, ui: &UiManager, glitch: f32) {
        self.draw_message_log(ui, glitch);

        let bar_w = 500.0;
        let bar_h = 30.0;
        let x = screen_width() / 2.0 - bar_w / 2.0;
        let y = screen_height() - 150.0;

        draw_rectangle_rounded(Rect::new(x, y, bar_w, bar_h), 0.5, 8, ui.theme.surface);
        draw_rectangle_rounded_lines(Rect::new(x, y, bar_w, bar_h), 0.5, 8, 2.0, ui.theme.border);
        draw_rectangle_rounded(
            Rect::new(x, y, bar_w * self.step_progress, bar_h),
            0.5,
            8,
            ui.theme.primary,
        );

        let pct = format!("{:.0}%", self.step_progress * 100.0);
        let pct_dims = measure_text(&pct, ui.font("bold"), 16, 1.0);
        draw_text_ex(
            &pct,
            x + bar_w / 2.0 - pct_dims.width / 2.0,
            y + bar_h / 2.0 + 6.0,
            TextParams {
                font: ui.font("bold"),
                font_size: 16,
                color: ui.theme.text_primary,
                ..Default::default()
            },
        );
    }

    fn draw_configuration(&self, _assets: &AssetManager, ui: &UiManager, glitch: f32) {
        self.draw_message_log(ui, glitch);
        self.draw_config_options(ui, glitch);
    }

    fn draw_first_boot(&self, assets: &AssetManager, ui: &UiManager, glitch: f32) {
        self.draw_message_log(ui, glitch);
        self.draw_limine_boot(assets, ui, glitch);
    }

    fn draw_dell_incident(&self, assets: &AssetManager, ui: &UiManager, glitch: f32) {
        self.draw_message_log(ui, glitch);
        self.draw_incident_effects(assets, ui, glitch);
    }

    fn draw_bios_guardian_intro(&self, assets: &AssetManager, ui: &UiManager, glitch: f32) {
        self.draw_message_log(ui, glitch);
        assets.draw_haliade(
            "logo",
            Vec2::new(screen_width() / 2.0, screen_height() / 2.0 - 50.0),
            1.5,
            Color::new(1.0, 0.0, 0.2, 1.0),
        );

        let text = "PRESS ANY KEY TO ENGAGE";
        let dims = measure_text(text, ui.font("bold"), 24, 1.0);
        let alpha = (self.animation_timer * 2.0).sin().abs();
        draw_text_ex(
            text,
            screen_width() / 2.0 - dims.width / 2.0,
            screen_height() - 100.0,
            TextParams {
                font: ui.font("bold"),
                font_size: 24,
                color: Color::new(1.0, 0.0, 0.2, alpha),
                ..Default::default()
            },
        );
    }

    fn draw_complete(&self, _assets: &AssetManager, ui: &UiManager) {
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(0.0, 0.1, 0.05, 1.0),
        );

        let text = "HaliadeSYS is now running.";
        let dims = measure_text(text, ui.font("bold"), 32, 1.0);
        draw_text_ex(
            text,
            screen_width() / 2.0 - dims.width / 2.0,
            screen_height() / 2.0 - 50.0,
            TextParams {
                font: ui.font("bold"),
                font_size: 32,
                color: ui.theme.success,
                ..Default::default()
            },
        );

        let text2 = "Dell hardware status: questionable.";
        let dims2 = measure_text(text2, ui.font("regular"), 18, 1.0);
        draw_text_ex(
            text2,
            screen_width() / 2.0 - dims2.width / 2.0,
            screen_height() / 2.0,
            TextParams {
                font: ui.font("regular"),
                font_size: 18,
                color: ui.theme.warning,
                ..Default::default()
            },
        );

        let text3 = "System recovery: successful.";
        let dims3 = measure_text(text3, ui.font("regular"), 18, 1.0);
        draw_text_ex(
            text3,
            screen_width() / 2.0 - dims3.width / 2.0,
            screen_height() / 2.0 + 40.0,
            TextParams {
                font: ui.font("regular"),
                font_size: 18,
                color: ui.theme.text_primary,
                ..Default::default()
            },
        );
    }

    fn draw_message_log(&self, ui: &UiManager, glitch: f32) {
        let log_h = 200.0;
        let log_y = screen_height() - log_h - 20.0;
        let log_x = 40.0;
        let log_w = screen_width() - 80.0;

        draw_rectangle_rounded(
            Rect::new(log_x, log_y, log_w, log_h),
            0.05,
            12,
            Color::new(0.0, 0.0, 0.0, 0.8),
        );
        draw_rectangle_rounded_lines(
            Rect::new(log_x, log_y, log_w, log_h),
            0.05,
            12,
            1.0,
            ui.theme.border,
        );

        let visible_count = 8;
        let start = self.message_index.saturating_sub(visible_count);

        for i in start..self.message_index.min(self.messages.len()) {
            let msg = &self.messages[i];
            let line_y = log_y + 15.0 + (i - start) as f32 * 22.0;
            let prefix = format!("[{}] ", msg.speaker);
            let full_text = format!("{}{}", prefix, msg.text);

            let display_len = if i == self.message_index {
                (self.typing_effect.min(full_text.len() as f32)) as usize
            } else {
                full_text.len()
            };
            let display_text = &full_text[..display_len.min(full_text.len())];

            let glitch_color = if glitch > 0.0 && rand::gen_range(0.0, 1.0) < glitch * 0.1 {
                Color::new(
                    rand::gen_range(0.0, 1.0),
                    rand::gen_range(0.0, 1.0),
                    rand::gen_range(0.0, 1.0),
                    1.0,
                )
            } else {
                msg.color
            };

            draw_text_ex(
                display_text,
                log_x + 15.0,
                line_y,
                TextParams {
                    font: ui.font("mono"),
                    font_size: 14,
                    color: glitch_color,
                    ..Default::default()
                },
            );
        }
    }

    fn draw_dell_logo(&self, assets: &AssetManager, ui: &UiManager, _glitch: f32) {
        assets.draw_dell(
            "main",
            Vec2::new(screen_width() / 2.0, screen_height() / 2.0 - 100.0),
            0.0,
            1.5,
            ui.theme.text_primary,
        );
    }

    fn draw_bios_ui(&self, _assets: &AssetManager, ui: &UiManager, _glitch: f32) {
        let items = [
            "Boot Priority",
            "Secure Boot",
            "UEFI Mode",
            "Hardware Monitor",
            "Exit",
        ];
        for (i, item) in items.iter().enumerate() {
            let y = screen_height() / 2.0 - 100.0 + i as f32 * 40.0;
            let color = if i == 0 {
                ui.theme.primary
            } else {
                ui.theme.text_secondary
            };
            draw_text_ex(
                item,
                screen_width() / 2.0 - 100.0,
                y,
                TextParams {
                    font: ui.font("regular"),
                    font_size: 18,
                    color,
                    ..Default::default()
                },
            );
        }
    }

    fn draw_disk_ui(&self, _assets: &AssetManager, ui: &UiManager, _glitch: f32) {
        draw_text_ex(
            "/dev/nvme0n1  [256GB]  [DELL NVMe]",
            screen_width() / 2.0 - 150.0,
            screen_height() / 2.0,
            TextParams {
                font: ui.font("mono"),
                font_size: 16,
                color: ui.theme.primary,
                ..Default::default()
            },
        );
    }

    fn draw_config_options(&self, ui: &UiManager, _glitch: f32) {
        let start_y = screen_height() / 2.0 - 100.0;
        for (i, opt) in self.config_options.iter().enumerate() {
            let y = start_y + i as f32 * 45.0;
            let color = if i == self.selected_config {
                ui.theme.primary
            } else {
                ui.theme.text_secondary
            };
            draw_text_ex(
                format!("{}: {}", opt.label, opt.value),
                screen_width() / 2.0 - 200.0,
                y,
                TextParams {
                    font: ui.font("regular"),
                    font_size: 16,
                    color,
                    ..Default::default()
                },
            );
        }
    }

    fn draw_limine_boot(&self, _assets: &AssetManager, ui: &UiManager, _glitch: f32) {
        let entries = ["HaliadeSYS 1.0 (Savonius)", "Generations >"];
        for (i, entry) in entries.iter().enumerate() {
            let y = screen_height() / 2.0 + 50.0 + i as f32 * 40.0;
            let color = if i == 0 {
                ui.theme.success
            } else {
                ui.theme.text_secondary
            };
            draw_text_ex(
                entry,
                screen_width() / 2.0 - 120.0,
                y,
                TextParams {
                    font: ui.font("regular"),
                    font_size: 18,
                    color,
                    ..Default::default()
                },
            );
        }
    }

    fn draw_incident_effects(&self, assets: &AssetManager, ui: &UiManager, glitch: f32) {
        let dell_x = screen_width() / 2.0;
        let dell_y = screen_height() / 2.0 - 50.0;

        let shake_x = (self.animation_timer * 50.0).sin() * glitch * 20.0;
        let shake_y = (self.animation_timer * 30.0).cos() * glitch * 10.0;

        let color = Color::new(
            ui.theme.text_primary.r * (1.0 - glitch * 0.5) + glitch * 1.0,
            ui.theme.text_primary.g * (1.0 - glitch * 0.5),
            ui.theme.text_primary.b * (1.0 - glitch * 0.5),
            1.0,
        );

        assets.draw_dell(
            "main",
            Vec2::new(dell_x + shake_x, dell_y + shake_y),
            (self.animation_timer * 10.0).sin() * glitch * 0.1,
            1.5,
            color,
        );

        for _i in 0..10 {
            let fx = dell_x + rand::gen_range(-100.0, 100.0) * glitch;
            let fy = dell_y + rand::gen_range(-80.0, 80.0) * glitch;
            let fc = Color::new(1.0, rand::gen_range(0.0, 0.5), 0.0, glitch);
            draw_circle(fx, fy, rand::gen_range(2.0, 8.0) * glitch, fc);
        }
    }

    pub fn cleanup(&mut self) {
        self.messages.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mission_with_messages(msgs: Vec<InstallMessage>) -> InstallationMission {
        let mut m = InstallationMission::new();
        m.messages = msgs;
        m.message_index = 0;
        m.message_timer = 0.0;
        m
    }

    fn msg(text: &str, delay: f32, auto: bool) -> InstallMessage {
        InstallMessage {
            text: text.to_string(),
            speaker: "TEST",
            color: Color::new(1.0, 1.0, 1.0, 1.0),
            delay,
            auto_advance: auto,
        }
    }

    #[macroquad::test]
    async fn installation_transitions() {
        let mut audio = crate::audio::AudioManager::silent_for_tests();
        let settings = Settings::default();

        // auto messages advance after their delay
        let mut m = mission_with_messages(vec![msg("a", 0.5, true), msg("b", 0.5, true)]);
        m.update_message_timing(0.4, &mut audio, &settings);
        assert_eq!(m.message_index, 0);
        m.update_message_timing(0.2, &mut audio, &settings);
        assert_eq!(m.message_index, 1);

        // manual messages wait for input
        let mut m = mission_with_messages(vec![msg("press something", 0.1, false)]);
        m.update_message_timing(1.0, &mut audio, &settings);
        assert_eq!(m.message_index, 0, "manual message must not auto-advance");

        // finished bios messages move on to installation media
        let mut m = InstallationMission::new();
        m.current_step = InstallationStep::BiosEntry;
        m.messages = vec![msg("only", 0.1, true)];
        m.message_index = 1;
        m.update_bios_entry(0.016, &mut audio, &settings);
        assert_eq!(m.current_step, InstallationStep::InstallationMedia);
    }
}
