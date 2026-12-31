// code sucks so we gotta throw a dell in this code
//⠀⠀⠀⠀⠀⠀  ⢀⣠⣤⣤⣶⣶⣶⣶⣤⣤⣄⡀⠀⠀⠀⠀⠀⠀⠀
// ⠀⠀   ⢀⣤⣾⣿⣿⠿⠟⠛⠛⠛⠛⠻⠿⣿⣿⣷⣤⡀⠀⠀⠀⠀
// ⠀   ⣴⣿⣿⠟⠋⠁⠀⠀⠀⠀⠀⠀⠀⠀⠈⠙⠻⣿⣿⣦⠀⠀⠀
//   ⢀⣾⣿⡿⠁⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠈⢿⣿⣷⡀⠀
//⠀  ⣾⣿⡟⠁⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠈⢻⣿⣷⠀
//  ⢠⣿⣿⠁⢰⣶⣶⣶⣄⢀⣴⡾⣂⣀⢰⣶⠀⠀⣶⣶⠀⠀⠈⣿⣿⡄
//  ⢸⣿⣿⠀⢸⣿⡇⣸⣿⣿⣧⣾⢋⣵⢾⣿⠀⠀⣿⣿⠀⠀⠀⣿⣿⡇
//  ⠘⣿⣿⡀⠸⠿⠿⠟⠋⠈⠛⢿⠟⠁⠸⠿⠿⠿⠻⠿⠿⠇⢀⣿⣿⠃
// ⠀ ⢿⣿⣧⡀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢀⣼⣿⡿⠀
// ⠀ ⠈⢿⣿⣷⡀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢀⣾⣿⡿⠁⠀
// ⠀⠀⠀ ⠻⣿⣿⣦⣄⡀⠀⠀⠀⠀⠀⠀⠀⠀⢀⣠⣴⣿⣿⠟⠀⠀⠀
// ⠀⠀⠀⠀⠈⠛⢿⣿⣿⣶⣦⣤⣤⣤⣤⣴⣶⣿⣿⡿⠛⠁⠀⠀⠀⠀
// ⠀⠀⠀⠀    ⠈⠙⠛⠛⠿⠿⠿⠿⠛⠛⠋⠁

use macroquad::prelude::*;
use serde::{Deserialize, Serialize};

fn mouse_pos() -> Vec2 {
    Vec2::new(mouse_position().0, mouse_position().1)
}
use crate::assets::AssetManager;
use crate::audio::AudioManager;
use crate::save::SaveData;
use crate::settings::Settings;
use crate::ui::{
    draw_rectangle_rounded, draw_rectangle_rounded_lines, plate, Button, Slider, UiManager,
};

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
    Desktop,
    DellIncident,
    Recovery,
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
    return_to_menu: bool,
    glitch_intensity: f32,
    power_on: bool,
    bios_secure_boot: bool,
    boot_order: Vec<&'static str>,
    disk_confirmed: bool,
    install_taps: u32,
    usb_pulled: bool,
    ending: bool,
    reduced_motion: bool,
    flashing_reduction: bool,
    skip_menu: bool,
    recovery_fault: usize,
    recovery_inspected: bool,
    recovery_cause: Option<usize>,
    recovery_feedback: String,
    fan_clips: u8,
    fan_puffs: u8,
    wipe_hold: f32,
    paste_hold: f32,
    paste_done: bool,
    screws_clicked: [bool; 4],
    ram_hold: f32,
    ram_seated: bool,
    cable_reseated: bool,
    cell_swapped: bool,
    clock_set: bool,
    boot_first: bool,
    panel_on: bool,
    idle_timer: f32,
    wrong_guesses: u32,
    // workbench: selected tool, spare parts, per-fault quality (0 none, 1 temporary, 2 permanent)
    recovery_tool: RepairTool,
    spare_fan: bool,
    spare_cooler: bool,
    coin_cells: u8,
    fan_air_hold: f32,
    fan_new_installed: bool,
    cooler_new_installed: bool,
    fan_curve_raised: bool,
    generation_restored: bool,
    ram_moved_slot: bool,
    diagnostics_shown: [bool; 4],
    fault_quality: [i32; 4],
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
// shared bottom contract for the linear install stages:
// interactive content above, console in the middle, one action strip at the bottom
struct StageLayout {
    log: Rect,
    action_y: f32,
    content_bottom: f32,
}

impl StageLayout {
    fn new() -> Self {
        let h = screen_height();
        let action_h = 50.0;
        let bottom_gap = 16.0;
        let action_y = h - bottom_gap - action_h;
        let log_bottom = action_y - 12.0;
        // never let the console eat the whole stage on short windows
        let log_h = 168.0_f32.min((log_bottom - 140.0).max(96.0));
        let log = Rect::new(40.0, log_bottom - log_h, screen_width() - 80.0, log_h);
        Self {
            log,
            action_y,
            content_bottom: log.y - 14.0,
        }
    }

    fn action_rect(&self, width: f32) -> Rect {
        Rect::new(
            screen_width() / 2.0 - width / 2.0,
            self.action_y,
            width,
            50.0,
        )
    }
}

struct ConfigOption {
    label: String,
    description: String,
    value: String,
    options: Vec<String>,
    selected: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RepairTool {
    Inspect,
    Driver,
    Meter,
    Air,
    Probe,
    Cable,
    Paste,
    Spare,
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
            return_to_menu: false,
            glitch_intensity: 0.0,
            power_on: false,
            bios_secure_boot: true,
            boot_order: vec!["NVMe", "USB", "Network"],
            disk_confirmed: false,
            install_taps: 0,
            usb_pulled: false,
            ending: false,
            reduced_motion: false,
            flashing_reduction: false,
            skip_menu: false,
            recovery_fault: 0,
            recovery_inspected: false,
            recovery_cause: None,
            recovery_feedback: String::new(),
            fan_clips: 0,
            fan_puffs: 0,
            wipe_hold: 0.0,
            paste_hold: 0.0,
            paste_done: false,
            screws_clicked: [false; 4],
            ram_hold: 0.0,
            ram_seated: false,
            cable_reseated: false,
            cell_swapped: false,
            clock_set: false,
            boot_first: false,
            panel_on: false,
            idle_timer: 0.0,
            wrong_guesses: 0,
            recovery_tool: RepairTool::Inspect,
            spare_fan: true,
            spare_cooler: true,
            coin_cells: 2,
            fan_air_hold: 0.0,
            fan_new_installed: false,
            cooler_new_installed: false,
            fan_curve_raised: false,
            generation_restored: false,
            ram_moved_slot: false,
            diagnostics_shown: [false; 4],
            fault_quality: [0; 4],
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
        self.reduced_motion = settings.reduced_motion();
        self.flashing_reduction = settings.flashing_reduction();

        // the final "HaliadeSYS is now running" screen auto-returns: no skip button there
        if self.show_skip && !self.skip_menu && self.current_step != InstallationStep::Complete {
            self.skip_button.rect = Rect::new(screen_width() - 140.0, 20.0, 120.0, 40.0);
            if self.skip_button.update(dt, mouse_pos()) {
                self.skip_menu = true;
                return;
            }
        }

        if self.skip_menu {
            self.update_skip_menu(audio, save_data, settings);
            self.update_messages(dt);
            return;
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
            InstallationStep::Installation => {
                self.update_installation(dt, audio, settings, save_data)
            }
            InstallationStep::Configuration => self.update_configuration(dt, audio, settings),
            InstallationStep::FirstBoot => self.update_first_boot(dt, audio, settings),
            InstallationStep::DellIncident => {
                self.update_dell_incident(dt, audio, save_data, settings)
            }
            InstallationStep::Desktop => self.update_desktop(dt, audio, save_data),
            InstallationStep::Recovery => self.update_recovery(dt, audio, save_data, settings),
            InstallationStep::Complete => {
                self.step_timer += dt;
                if self.step_timer > 2.5 {
                    self.return_to_menu = true;
                }
            }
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
        if !self.power_on {
            if is_mouse_button_pressed(MouseButton::Left)
                && Self::power_rect().contains(mouse_pos())
            {
                self.power_on = true;
                self.step_timer = 0.0;
                audio.play_sound("fan_spin");
            }
            return;
        }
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
                text: "Secure Boot is ON. The USB boots second.".to_string(),
                speaker: "BIOS",
                color: Color::new(1.0, 0.6, 0.6, 1.0),
                delay: 1.0,
                auto_advance: true,
            },
        ];
        self.message_index = 0;
        self.message_timer = 0.0;
    }

    fn bios_ready(&self) -> bool {
        !self.bios_secure_boot && self.boot_order.first() == Some(&"USB")
    }

    fn update_bios_entry(&mut self, dt: f32, audio: &mut AudioManager, settings: &Settings) {
        if self.message_index < self.messages.len() {
            self.update_message_timing(dt, audio, settings);
        }
        let mouse = mouse_pos();
        // clicks land even mid-log; ignoring them until the log finishes just felt broken
        let secure_rect = Rect::new(
            screen_width() / 2.0 - 260.0,
            screen_height() / 2.0 - 120.0,
            520.0,
            44.0,
        );
        if is_mouse_button_pressed(MouseButton::Left) && secure_rect.contains(mouse) {
            self.bios_secure_boot = !self.bios_secure_boot;
            audio.play_sound("menu_select");
        }
        // click USB to move it to the top; the list reorders live
        for i in 0..self.boot_order.len() {
            let rect = Rect::new(
                screen_width() / 2.0 - 260.0,
                screen_height() / 2.0 - 60.0 + i as f32 * 48.0,
                520.0,
                40.0,
            );
            if is_mouse_button_pressed(MouseButton::Left) && rect.contains(mouse) {
                if self.boot_order[i] == "USB" && i != 0 {
                    self.boot_order.remove(i);
                    self.boot_order.insert(0, "USB");
                    audio.play_sound("menu_navigate");
                }
            }
        }
        // confirm stays dead until both are right. no partial boots.
        let ready = self.bios_ready();
        self.next_button.rect = StageLayout::new().action_rect(260.0);
        self.next_button.label = "Save & boot from USB".to_string();
        self.next_button.enabled = ready;
        if ready && self.next_button.update(dt, mouse) {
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
        }
        if is_mouse_button_pressed(MouseButton::Left) {
            let mouse = mouse_pos();
            if Self::media_entry_rect(0).contains(mouse) {
                self.current_step = InstallationStep::DiskSelection;
                self.step_timer = 0.0;
                self.setup_disk_messages();
            } else if Self::media_entry_rect(1).contains(mouse) {
                self.push_log(
                    "NOTEBOOK",
                    "Generations unlock after the install.",
                    Color::new(0.85, 0.8, 0.5, 1.0),
                );
                audio.play_sound("error_beep");
            }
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
        }
        if !self.disk_confirmed {
            if is_mouse_button_pressed(MouseButton::Left)
                && Self::disk_entry_rect().contains(mouse_pos())
            {
                self.disk_confirmed = true;
                audio.play_sound("menu_select");
            }
            return;
        }
        self.next_button.rect = StageLayout::new().action_rect(300.0);
        self.next_button.label = "Erase this pretend disk".to_string();
        if self.next_button.update(dt, mouse_pos()) {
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

            // only the confirm plate writes partitions. slider release advancing was the bug.
            self.next_button.rect = StageLayout::new().action_rect(220.0);
            self.next_button.label = "Write partitions".to_string();
            if self.next_button.update(dt, mouse_pos()) {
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

    fn update_installation(
        &mut self,
        dt: f32,
        audio: &mut AudioManager,
        settings: &Settings,
        save_data: &mut SaveData,
    ) {
        self.step_progress += dt / 15.0;

        // tapping the chute is optional charity for the bolt count
        let chute = Rect::new(
            screen_width() - 230.0,
            screen_height() / 2.0 - 90.0,
            170.0,
            170.0,
        );
        if is_mouse_button_pressed(MouseButton::Left) && chute.contains(mouse_pos()) {
            self.install_taps += 1;
            if self.install_taps % 5 == 0 {
                save_data.add_currency(10);
                audio.play_sound("coin");
            } else {
                audio.play_sound("menu_navigate");
            }
        }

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
        if self.message_index < self.messages.len() {
            self.update_message_timing(dt, audio, settings);
        }
        if is_mouse_button_pressed(MouseButton::Left) {
            let mouse = mouse_pos();
            for i in 0..self.config_options.len() {
                if Self::config_row_rect(i).contains(mouse) {
                    self.selected_config = i;
                    let opt = &mut self.config_options[i];
                    if !opt.options.is_empty() {
                        opt.selected = (opt.selected + 1) % opt.options.len();
                        opt.value = opt.options[opt.selected].clone();
                    }
                    audio.play_sound("menu_navigate");
                    break;
                }
            }
        }
        self.next_button.rect = StageLayout::new().action_rect(220.0);
        self.next_button.label = "Apply".to_string();
        if self.message_index >= self.messages.len() && self.next_button.update(dt, mouse_pos()) {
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
            return;
        }
        self.next_button.rect = StageLayout::new().action_rect(220.0);
        if !self.usb_pulled {
            self.next_button.label = "Pull the USB".to_string();
            if self.next_button.update(dt, mouse_pos()) {
                self.usb_pulled = true;
                self.push_log(
                    "SYSTEM",
                    "USB removed. The disk is in charge now.",
                    Color::new(0.5, 0.9, 0.5, 1.0),
                );
                audio.play_sound("menu_select");
            }
        } else {
            self.next_button.label = "Reboot".to_string();
            if self.next_button.update(dt, mouse_pos()) {
                self.ending = false;
                self.current_step = InstallationStep::Desktop;
                self.step_timer = 0.0;
                audio.play_sound("success_chime");
            }
        }
    }

    fn setup_dell_incident_messages(&mut self) {
        let m = |text: &str, speaker: &'static str, color: Color, delay: f32| InstallMessage {
            text: text.to_string(),
            speaker,
            color,
            delay,
            auto_advance: true,
        };
        self.messages = vec![
            m(
                "HaliadeSYS installed successfully.",
                "SYSTEM",
                Color::new(0.0, 1.0, 0.5, 1.0),
                1.0,
            ),
            m(
                "fan0: 9999 RPM (advertised max: 2200)",
                "SYSTEM",
                Color::new(1.0, 0.7, 0.3, 1.0),
                1.5,
            ),
            m(
                "display: cable reports \"vibes\"",
                "SYSTEM",
                Color::new(1.0, 0.7, 0.3, 1.0),
                2.0,
            ),
            m(
                "ERROR 0x0D311: Dell detected.",
                "FIRMWARE",
                Color::new(1.0, 0.4, 0.4, 1.0),
                2.0,
            ),
            m(
                "Unfortunately, Dell detected Dell.",
                "FIRMWARE",
                Color::new(1.0, 0.35, 0.35, 1.0),
                1.5,
            ),
            m(
                "CPU 97 C. Have you tried not?",
                "SYSTEM",
                Color::new(1.0, 0.6, 0.3, 1.0),
                2.0,
            ),
            m(
                "Time is a suggestion.",
                "CLOCK",
                Color::new(0.85, 0.8, 0.5, 1.0),
                2.0,
            ),
            m(
                "Entering emergency mode.",
                "SYSTEM",
                Color::new(1.0, 0.5, 0.0, 1.0),
                2.0,
            ),
            m(
                "Haliade installed successfully. The Dell did not.",
                "NOTEBOOK",
                Color::new(0.43, 0.9, 0.63, 1.0),
                2.5,
            ),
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
                    self.go_recovery();
                }
            }
            DellIncidentPhase::Complete => {}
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
            // manual messages wait here. the 0.3s gate stops the opening click skipping them too.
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

    fn power_rect() -> Rect {
        Rect::new(
            screen_width() / 2.0 + 64.0,
            screen_height() / 2.0 - 178.0,
            36.0,
            36.0,
        )
    }

    fn media_entry_rect(i: usize) -> Rect {
        Rect::new(
            screen_width() / 2.0 - 150.0,
            screen_height() / 2.0 - 28.0 + i as f32 * 40.0,
            320.0,
            36.0,
        )
    }

    fn disk_entry_rect() -> Rect {
        Rect::new(
            screen_width() / 2.0 - 220.0,
            screen_height() / 2.0 - 24.0,
            440.0,
            48.0,
        )
    }

    fn config_row_rect(i: usize) -> Rect {
        // five 45px rows packed into the content region above the console
        let layout = StageLayout::new();
        let total = 5.0 * 45.0;
        let top = (layout.content_bottom - total).max(76.0);
        Rect::new(
            screen_width() / 2.0 - 200.0,
            top + i as f32 * 45.0,
            400.0,
            40.0,
        )
    }

    fn push_log(&mut self, speaker: &'static str, text: &str, color: Color) {
        // one log entry per line (draw_text has no newline handling)
        for line in text.lines() {
            self.messages.push(InstallMessage {
                text: line.to_string(),
                speaker,
                color,
                delay: 0.0,
                auto_advance: true,
            });
        }
        self.message_index = self.messages.len();
        self.typing_effect = 999.0;
    }

    fn case_rect() -> Rect {
        Rect::new(40.0, 70.0, 680.0, 400.0)
    }

    fn notebook_rect() -> Rect {
        let case_r = Self::case_rect();
        Rect::new(
            case_r.right() + 24.0,
            70.0,
            screen_width() - case_r.right() - 48.0,
            (screen_height() - 100.0).clamp(470.0, 600.0),
        )
    }

    fn hs(fx: f32, fy: f32, fw: f32, fh: f32) -> Rect {
        let c = Self::case_rect();
        Rect::new(c.x + c.w * fx, c.y + c.h * fy, c.w * fw, c.h * fh)
    }

    fn fan_rect() -> Rect {
        Self::hs(0.28, 0.22, 0.26, 0.38)
    }

    fn clip_rect() -> Rect {
        Self::hs(0.88, 0.52, 0.09, 0.16)
    }

    fn ram_rect() -> Rect {
        Self::hs(0.64, 0.16, 0.32, 0.44)
    }

    fn stick_rect() -> Rect {
        Self::hs(0.82, 0.20, 0.12, 0.38)
    }

    fn display_cable_rect() -> Rect {
        Self::hs(0.78, 0.44, 0.16, 0.18)
    }

    fn cell_rect() -> Rect {
        Self::hs(0.12, 0.56, 0.20, 0.28)
    }

    fn screw_rects() -> [Rect; 4] {
        let f = Self::fan_rect();
        let s = 30.0;
        [
            Rect::new(f.x + 4.0, f.y + 4.0, s, s),
            Rect::new(f.right() - s - 4.0, f.y + 4.0, s, s),
            Rect::new(f.x + 4.0, f.bottom() - s - 4.0, s, s),
            Rect::new(f.right() - s - 4.0, f.bottom() - s - 4.0, s, s),
        ]
    }

    fn inspect_rect(&self) -> Rect {
        match self.recovery_fault {
            0 | 1 => Self::fan_rect(),
            2 => Self::ram_rect(),
            _ => Self::cell_rect(),
        }
    }

    fn fault_title(idx: usize) -> &'static str {
        match idx {
            0 => "Screaming fan",
            1 => "Overheating",
            2 => "Flicker and beeps",
            _ => "1970 and wrong boot order",
        }
    }

    fn fault_evidence(idx: usize) -> &'static str {
        match idx {
            0 => "Cable slapping the fan blades.\nA dust bunny with a name tag.",
            1 => "The cooler rocks when nudged.\nPaste dated 2014.",
            2 => "Three beeps. One RAM stick sits at 8 degrees.\nDisplay cable half out.",
            _ => "Coin cell reads 0.4 V.\nThe clock thinks it is 1 Jan 1970.",
        }
    }

    fn fault_causes(idx: usize) -> [&'static str; 3] {
        match idx {
            0 => ["Reinstall Haliade", "Cable slapping the fan", "Hit it"],
            1 => [
                "Dry 2014 paste, loose cooler",
                "Haliade overheating bug",
                "Hit it",
            ],
            2 => [
                "Hit it",
                "Unseated RAM, loose display cable",
                "Haliade display driver",
            ],
            _ => [
                "Dead coin cell, wrong boot order",
                "Throw it",
                "Reinstall Haliade",
            ],
        }
    }

    fn fault_correct(idx: usize) -> usize {
        match idx {
            0 => 1,
            1 => 0,
            2 => 1,
            _ => 0,
        }
    }

    fn wrong_reason(idx: usize, choice: usize) -> &'static str {
        let t = Self::fault_causes(idx)[choice];
        if t == "Reinstall Haliade"
            || t == "Haliade overheating bug"
            || t == "Haliade display driver"
        {
            "Haliade has done nothing wrong."
        } else if t == "Hit it" {
            "It works for two seconds. Then it is worse."
        } else if t == "Throw it" {
            "The Thrower picks it up, looks at you, puts it down."
        } else {
            "The evidence disagrees."
        }
    }

    fn fix_hint(idx: usize) -> &'static str {
        match idx {
            0 => "Clip the orange cable (3 clicks), then blow the fan (3 puffs).",
            1 => "Hold Wipe, hold Paste to a pea, click the 4 screws.",
            2 => "Hold the tilted stick until it clicks. Reseat the cable.",
            _ => "Swap the cell, set the clock, put HaliadeSYS first.",
        }
    }

    fn fault_quality(&self) -> i32 {
        match self.recovery_fault {
            0 => {
                if self.fan_new_installed || (self.fan_clips >= 3 && self.fan_puffs >= 3) {
                    2
                } else if self.fan_air_hold >= 1.5 {
                    1
                } else {
                    0
                }
            }
            1 => {
                if self.cooler_new_installed
                    || (self.paste_done && self.screws_clicked.iter().all(|s| *s))
                {
                    2
                } else if self.fan_curve_raised {
                    1
                } else {
                    0
                }
            }
            2 => {
                if (self.ram_seated && self.cable_reseated) || self.ram_moved_slot {
                    2
                } else if self.cable_reseated {
                    1
                } else {
                    0
                }
            }
            3 => {
                if self.cell_swapped && self.clock_set && self.boot_first {
                    2
                } else if self.generation_restored {
                    1
                } else {
                    0
                }
            }
            _ => 0,
        }
    }

    fn fix_complete(&self) -> bool {
        self.fault_quality() > 0
    }

    fn fault_readings(idx: usize) -> [(&'static str, &'static str, &'static str); 3] {
        match idx {
            0 => [
                ("fan voltage", "12.4 V", "12 V"),
                ("fan speed", "9999 rpm", "max 2200"),
                ("cable contact", "intermittent", "solid"),
            ],
            1 => [
                ("cpu temp", "97 C", "<= 70 C"),
                ("paste age", "2014", "fresh"),
                ("cooler torque", "loose", "tight"),
            ],
            2 => [
                ("slot A voltage", "1.08 V", "1.20 V"),
                ("stick angle", "8 deg", "0 deg"),
                ("display link", "half seated", "locked"),
            ],
            _ => [
                ("coin cell", "0.4 V", "3.0 V"),
                ("clock", "1 Jan 1970", "today"),
                ("boot order", "NVMe first", "USB first"),
            ],
        }
    }

    fn tool_rects() -> [Rect; 8] {
        let case_r = Self::case_rect();
        let mut rects = [Rect::new(0.0, 0.0, 80.0, 44.0); 8];
        for (i, r) in rects.iter_mut().enumerate() {
            *r = Rect::new(
                case_r.x + i as f32 * 86.0,
                case_r.bottom() + 8.0,
                80.0,
                44.0,
            );
        }
        rects
    }

    fn tool_from_index(i: usize) -> RepairTool {
        match i {
            1 => RepairTool::Driver,
            2 => RepairTool::Meter,
            3 => RepairTool::Air,
            4 => RepairTool::Probe,
            5 => RepairTool::Cable,
            6 => RepairTool::Paste,
            7 => RepairTool::Spare,
            _ => RepairTool::Inspect,
        }
    }

    fn missing_hint(&self) -> &'static str {
        match self.recovery_fault {
            0 => "Clip the cable, then clear the fan.",
            1 => "Wipe, paste pea dot, four screws.",
            2 => "Seat the stick, reseat the cable.",
            _ => "Cell, clock, boot order.",
        }
    }

    fn setup_fault(&mut self, idx: usize) {
        self.recovery_fault = idx;
        self.recovery_inspected = false;
        self.recovery_cause = None;
        self.recovery_feedback = String::new();
        self.fan_clips = 0;
        self.fan_puffs = 0;
        self.wipe_hold = 0.0;
        self.paste_hold = 0.0;
        self.paste_done = false;
        self.screws_clicked = [false; 4];
        self.ram_hold = 0.0;
        self.ram_seated = false;
        self.cable_reseated = false;
        self.cell_swapped = false;
        self.clock_set = false;
        self.boot_first = false;
        self.idle_timer = 0.0;
        self.push_log(
            "NOTEBOOK",
            &format!("Fault {}: {}", idx + 1, Self::fault_title(idx)),
            Color::new(0.43, 0.9, 0.63, 1.0),
        );
    }

    fn go_recovery(&mut self) {
        self.current_step = InstallationStep::Recovery;
        self.glitch_intensity = 0.0;
        self.setup_fault(0);
        self.push_log(
            "NOTEBOOK",
            "Haliade installed successfully. The Dell did not.",
            Color::new(0.43, 0.9, 0.63, 1.0),
        );
    }

    // where the text block above the buttons ends; mirrors draw_recovery line-by-line
    fn text_bottom(&self) -> f32 {
        let nb = Self::notebook_rect();
        if self.recovery_fault >= 4 {
            let objective = if self.panel_on {
                "Panel on. Press Power.\nOne screw is left over."
            } else {
                "Click the side panel edge\nto put the cover back."
            };
            return nb.y + 78.0 + 40.0 + objective.lines().count() as f32 * 24.0;
        }
        let mut ty = nb.y + 78.0 + 42.0;
        let objective = if !self.recovery_inspected {
            "Click the part that makes\nthe noise."
        } else if self.recovery_cause.is_none() {
            "What is the cause?\nPick one. Wrong costs nothing."
        } else {
            "Fix it, then press Test."
        };
        ty += objective.lines().count() as f32 * 24.0 + 8.0;
        if self.recovery_inspected {
            ty += Self::fault_evidence(self.recovery_fault).lines().count() as f32 * 22.0 + 6.0;
        }
        if self.diagnostics_shown[self.recovery_fault] {
            ty += 3.0 * 20.0;
        }
        ty
    }

    // buttons always start below the text, capped so the stack still clears the test plate
    fn actions_top(&self) -> f32 {
        (self.text_bottom() + 12.0).min(Self::test_rect().y - 200.0)
    }

    fn cause_rects_at(top: f32) -> [Rect; 3] {
        let nb = Self::notebook_rect();
        [
            Rect::new(nb.x + 24.0, top, nb.w - 48.0, 48.0),
            Rect::new(nb.x + 24.0, top + 58.0, nb.w - 48.0, 48.0),
            Rect::new(nb.x + 24.0, top + 116.0, nb.w - 48.0, 48.0),
        ]
    }

    fn cause_rects(&self) -> [Rect; 3] {
        Self::cause_rects_at(self.actions_top())
    }

    fn fault1_rects(&self) -> (Rect, Rect, Rect) {
        let nb = Self::notebook_rect();
        let top = self.actions_top();
        (
            Rect::new(nb.x + 24.0, top, 150.0, 48.0),
            Rect::new(nb.x + 190.0, top, 150.0, 48.0),
            Rect::new(nb.x + 24.0, top + 58.0, 280.0, 48.0),
        )
    }

    fn fault3_rects(&self) -> (Rect, Rect, Rect) {
        let nb = Self::notebook_rect();
        let top = self.actions_top();
        (
            Rect::new(nb.x + 24.0, top, 200.0, 48.0),
            Rect::new(nb.x + 24.0, top + 58.0, 280.0, 48.0),
            Rect::new(nb.x + 24.0, top + 116.0, 280.0, 44.0),
        )
    }

    fn fault2_rect(&self) -> Rect {
        let nb = Self::notebook_rect();
        Rect::new(nb.x + 24.0, self.actions_top(), 280.0, 48.0)
    }

    fn test_rect() -> Rect {
        let nb = Self::notebook_rect();
        Rect::new(nb.x + 24.0, nb.bottom() - 68.0, nb.w - 48.0, 52.0)
    }

    fn update_recovery(
        &mut self,
        dt: f32,
        audio: &mut AudioManager,
        save_data: &mut SaveData,
        settings: &Settings,
    ) {
        let mouse = mouse_pos();
        let mouse_down = is_mouse_button_down(MouseButton::Left);
        let pressed = is_mouse_button_pressed(MouseButton::Left);
        self.idle_timer += dt;

        // reassemble stage
        if self.recovery_fault >= 4 {
            let case_r = Self::case_rect();
            let panel = Rect::new(case_r.right() - 26.0, case_r.y, 26.0, case_r.h);
            if !self.panel_on && pressed && panel.contains(mouse) {
                self.panel_on = true;
                self.idle_timer = 0.0;
                self.push_log(
                    "NOTEBOOK",
                    "One screw left over. Pocket it.",
                    Color::new(0.43, 0.9, 0.63, 1.0),
                );
                audio.play_sound("menu_select");
            }
            let power = Self::test_rect();
            if self.panel_on && pressed && power.contains(mouse) {
                self.ending = true;
                self.current_step = InstallationStep::Desktop;
                self.step_timer = 0.0;
                audio.play_sound("success_chime");
            }
            let _ = save_data;
            return;
        }

        // tool row actually selects; the meter also pops this fault's readings
        if pressed {
            for (i, rect) in Self::tool_rects().iter().enumerate() {
                if rect.contains(mouse) {
                    self.recovery_tool = Self::tool_from_index(i);
                    if self.recovery_tool == RepairTool::Meter {
                        self.diagnostics_shown[self.recovery_fault] = true;
                    }
                    self.idle_timer = 0.0;
                    audio.play_sound("menu_navigate");
                }
            }
        }

        if !self.recovery_inspected {
            if pressed && self.inspect_rect().contains(mouse) {
                self.recovery_inspected = true;
                self.idle_timer = 0.0;
                self.push_log(
                    "NOTEBOOK",
                    Self::fault_evidence(self.recovery_fault),
                    Color::new(0.85, 0.8, 0.5, 1.0),
                );
                audio.play_sound("menu_navigate");
            }
            return;
        }

        if self.recovery_cause.is_none() {
            for (i, rect) in self.cause_rects().iter().enumerate() {
                if pressed && rect.contains(mouse) {
                    self.idle_timer = 0.0;
                    if i == Self::fault_correct(self.recovery_fault) {
                        self.recovery_cause = Some(i);
                        self.recovery_feedback = Self::fix_hint(self.recovery_fault).to_string();
                        self.push_log(
                            "NOTEBOOK",
                            "Cause found. Now fix it, then Test.",
                            Color::new(0.43, 0.9, 0.63, 1.0),
                        );
                        audio.play_sound("success_chime");
                    } else {
                        self.wrong_guesses += 1;
                        let reason = Self::wrong_reason(self.recovery_fault, i);
                        self.recovery_feedback = reason.to_string();
                        self.push_log("NOTEBOOK", reason, Color::new(1.0, 0.5, 0.4, 1.0));
                        audio.play_sound("error_beep");
                    }
                }
            }
            return;
        }

        match self.recovery_fault {
            0 => {
                if pressed && Self::clip_rect().contains(mouse) && self.fan_clips < 3 {
                    self.fan_clips += 1;
                    self.idle_timer = 0.0;
                    audio.play_sound("menu_navigate");
                }
                if pressed
                    && Self::fan_rect().contains(mouse)
                    && self.fan_clips >= 3
                    && self.fan_puffs < 3
                {
                    self.fan_puffs += 1;
                    self.idle_timer = 0.0;
                    audio.play_sound("bounce");
                }
                if self.recovery_tool == RepairTool::Air
                    && Self::fan_rect().contains(mouse)
                    && mouse_down
                {
                    self.fan_air_hold += dt;
                    self.idle_timer = 0.0;
                }
            }
            1 => {
                let (wipe, paste, curve) = self.fault1_rects();
                if pressed && curve.contains(mouse) {
                    self.fan_curve_raised = true;
                    self.idle_timer = 0.0;
                    audio.play_sound("menu_select");
                }
                if wipe.contains(mouse) && mouse_down {
                    self.wipe_hold += dt;
                    self.idle_timer = 0.0;
                }
                if paste.contains(mouse) && mouse_down {
                    self.paste_hold += dt;
                    self.idle_timer = 0.0;
                } else if self.paste_hold > 0.0 && is_mouse_button_released(MouseButton::Left) {
                    if self.paste_hold >= 0.5 && self.paste_hold <= 1.2 && self.wipe_hold >= 1.0 {
                        self.paste_done = true;
                        self.recovery_feedback = "Pea-sized dot. Perfect.".to_string();
                        audio.play_sound("success_chime");
                    } else if self.paste_hold > 1.2 {
                        self.recovery_feedback =
                            "A comic mountain of paste. Wipe and retry.".to_string();
                        self.wipe_hold = 0.0;
                        audio.play_sound("error_beep");
                    } else {
                        self.recovery_feedback = "That dot is homeopathic.".to_string();
                    }
                    self.paste_hold = 0.0;
                }
                if self.paste_done {
                    for (i, rect) in Self::screw_rects().iter().enumerate() {
                        if pressed && rect.contains(mouse) && !self.screws_clicked[i] {
                            self.screws_clicked[i] = true;
                            self.idle_timer = 0.0;
                            audio.play_sound("menu_navigate");
                        }
                    }
                }
            }
            2 => {
                if Self::stick_rect().contains(mouse) && mouse_down {
                    self.ram_hold += dt;
                    self.idle_timer = 0.0;
                    if self.ram_hold >= 0.8 && !self.ram_seated {
                        self.ram_seated = true;
                        audio.play_sound("success_chime");
                    }
                }
                if pressed && Self::display_cable_rect().contains(mouse) {
                    self.cable_reseated = true;
                    self.idle_timer = 0.0;
                    audio.play_sound("menu_select");
                }
                if pressed && self.fault2_rect().contains(mouse) {
                    self.ram_moved_slot = true;
                    self.idle_timer = 0.0;
                    audio.play_sound("menu_select");
                }
            }
            _ => {
                if pressed && Self::cell_rect().contains(mouse) && self.coin_cells > 0 {
                    self.coin_cells -= 1;
                    self.cell_swapped = true;
                    self.idle_timer = 0.0;
                    audio.play_sound("upgrade");
                }
                let (clock, boot, restore) = self.fault3_rects();
                if pressed && restore.contains(mouse) {
                    self.generation_restored = true;
                    self.idle_timer = 0.0;
                    audio.play_sound("menu_select");
                }
                if pressed && clock.contains(mouse) {
                    self.clock_set = true;
                    self.idle_timer = 0.0;
                    audio.play_sound("menu_select");
                }
                if pressed && boot.contains(mouse) {
                    self.boot_first = true;
                    self.idle_timer = 0.0;
                    audio.play_sound("menu_select");
                }
            }
        }

        let test = Self::test_rect();
        if pressed && test.contains(mouse) {
            self.idle_timer = 0.0;
            if self.fix_complete() {
                let pass_line = match self.recovery_fault {
                    0 => "Pitch drops to a hum.",
                    1 => "Temperature needle falls to 41 C.",
                    2 => "Steady picture. One beep.",
                    _ => "POST passes clean.",
                };
                self.push_log("TEST", pass_line, Color::new(0.43, 0.9, 0.63, 1.0));
                audio.play_sound("success_chime");
                if self.recovery_fault >= 3 {
                    self.recovery_fault = 4;
                    self.push_log(
                        "NOTEBOOK",
                        "All faults fixed. Reassemble the case.",
                        Color::new(0.43, 0.9, 0.63, 1.0),
                    );
                } else {
                    let next = self.recovery_fault + 1;
                    self.setup_fault(next);
                }
            } else {
                self.recovery_feedback = self.missing_hint().to_string();
                audio.play_sound("error_beep");
            }
        }
        let _ = settings;
    }

    fn draw_recovery(&self, assets: &AssetManager, ui: &UiManager) {
        use crate::ui::{plate, INK, PAPER};
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            ui.theme.background,
        );

        let case_r = Self::case_rect();
        plate(case_r, 16.0, crate::ui::PANEL, 3.0);
        if let Some(tex) = assets.art("mission_open_case") {
            draw_texture_ex(
                tex,
                case_r.x + 8.0,
                case_r.y + 8.0,
                Color::new(1.0, 1.0, 1.0, 1.0),
                DrawTextureParams {
                    dest_size: Some(vec2(case_r.w - 16.0, case_r.h - 16.0)),
                    ..Default::default()
                },
            );
        }
        if self.recovery_fault >= 4 && self.panel_on {
            plate(
                Rect::new(case_r.right() - 26.0, case_r.y, 26.0, case_r.h),
                4.0,
                crate::ui::CHASSIS_HI,
                2.0,
            );
        }

        let pulse_alpha = 0.55 + 0.45 * (self.animation_timer * 4.0).sin();
        let hint_active = self.idle_timer > 20.0;
        let outline = |r: Rect, col: Color| {
            crate::ui::plate_colored(r, 8.0, Color::new(0.0, 0.0, 0.0, 0.0), 3.0, col);
        };
        if self.recovery_fault < 4 {
            if !self.recovery_inspected && hint_active {
                let c = Color::new(PAPER.r, PAPER.g, PAPER.b, pulse_alpha);
                outline(self.inspect_rect(), c);
            }
            if self.recovery_cause.is_some() {
                match self.recovery_fault {
                    0 => {
                        outline(Self::clip_rect(), PAPER);
                        outline(Self::fan_rect(), ui.theme.primary);
                        for i in 0..self.fan_clips {
                            draw_circle(
                                Self::clip_rect().x + 8.0 + i as f32 * 10.0,
                                Self::clip_rect().y - 8.0,
                                4.0,
                                ui.theme.warning,
                            );
                        }
                    }
                    1 => {
                        outline(Self::fan_rect(), ui.theme.primary);
                        for (i, rect) in Self::screw_rects().iter().enumerate() {
                            if self.screws_clicked[i] {
                                draw_circle(
                                    rect.center().x,
                                    rect.center().y,
                                    7.0,
                                    ui.theme.success,
                                );
                            } else {
                                draw_circle_lines(
                                    rect.center().x,
                                    rect.center().y,
                                    7.0,
                                    2.0,
                                    PAPER,
                                );
                            }
                        }
                    }
                    2 => {
                        outline(Self::stick_rect(), ui.theme.primary);
                        outline(Self::display_cable_rect(), ui.theme.primary);
                        if self.ram_seated {
                            draw_text_ex(
                                "CLICK",
                                Self::stick_rect().x,
                                Self::stick_rect().y - 8.0,
                                TextParams {
                                    font: ui.font("mono"),
                                    font_size: 14,
                                    color: ui.theme.success,
                                    ..Default::default()
                                },
                            );
                        }
                    }
                    _ => {
                        outline(Self::cell_rect(), ui.theme.primary);
                    }
                }
            }
        }

        // tool row under the case
        {
            let tool_names = [
                "Inspect", "Driver", "Meter", "Air", "Probe", "Cable", "Paste", "Spare",
            ];
            for (i, rect) in Self::tool_rects().iter().enumerate() {
                let selected = Self::tool_from_index(i) == self.recovery_tool;
                plate(*rect, 8.0, if selected { PAPER } else { INK }, 3.0);
                let d = measure_text(tool_names[i], ui.font("condensed-bold"), 16, 1.0);
                draw_text_ex(
                    tool_names[i],
                    rect.center().x - d.width / 2.0,
                    rect.center().y + 5.0,
                    TextParams {
                        font: ui.font("condensed-bold"),
                        font_size: 16,
                        color: if selected { INK } else { PAPER },
                        ..Default::default()
                    },
                );
            }
            let inv = format!(
                "spares: fan x{} · cooler x{} · cells x{}",
                self.spare_fan as u8, self.spare_cooler as u8, self.coin_cells
            );
            draw_text_ex(
                &inv,
                case_r.x,
                case_r.bottom() + 66.0,
                TextParams {
                    font: ui.font("mono"),
                    font_size: 13,
                    color: ui.theme.text_secondary,
                    ..Default::default()
                },
            );
        }

        let nb = Self::notebook_rect();
        plate(nb, 16.0, crate::ui::PANEL, 3.0);
        let title = "NOTEBOOK";
        draw_text_ex(
            title,
            nb.x + 24.0,
            nb.y + 40.0,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: 28,
                color: PAPER,
                ..Default::default()
            },
        );

        let mut ty = nb.y + 78.0;
        let draw_wrapped =
            |ui: &UiManager, text: &str, x: f32, y: &mut f32, size: u16, color: Color| {
                for line in text.lines() {
                    draw_text_ex(
                        line,
                        x,
                        *y,
                        TextParams {
                            font: ui.font("regular"),
                            font_size: size,
                            color,
                            ..Default::default()
                        },
                    );
                    *y += size as f32 + 6.0;
                }
            };

        if self.recovery_fault >= 4 {
            draw_text_ex(
                "REASSEMBLE",
                nb.x + 24.0,
                ty,
                TextParams {
                    font: ui.font("condensed-bold"),
                    font_size: 26,
                    color: PAPER,
                    ..Default::default()
                },
            );
            ty += 40.0;
            let objective = if self.panel_on {
                "Panel on. Press Power.\nOne screw is left over."
            } else {
                "Click the side panel edge\nto put the cover back."
            };
            draw_wrapped(
                ui,
                objective,
                nb.x + 24.0,
                &mut ty,
                18,
                ui.theme.text_secondary,
            );
        } else {
            draw_text_ex(
                Self::fault_title(self.recovery_fault),
                nb.x + 24.0,
                ty,
                TextParams {
                    font: ui.font("condensed-bold"),
                    font_size: 30,
                    color: PAPER,
                    ..Default::default()
                },
            );
            ty += 42.0;
            let objective = if !self.recovery_inspected {
                "Click the part that makes\nthe noise."
            } else if self.recovery_cause.is_none() {
                "What is the cause?\nPick one. Wrong costs nothing."
            } else {
                "Fix it, then press Test."
            };
            draw_wrapped(
                ui,
                objective,
                nb.x + 24.0,
                &mut ty,
                18,
                ui.theme.text_secondary,
            );
            ty += 8.0;
            if self.recovery_inspected {
                draw_wrapped(
                    ui,
                    Self::fault_evidence(self.recovery_fault),
                    nb.x + 24.0,
                    &mut ty,
                    16,
                    ui.theme.text_primary,
                );
                ty += 6.0;
            }

            if self.diagnostics_shown[self.recovery_fault] {
                for (label, value, normal) in Self::fault_readings(self.recovery_fault) {
                    draw_text_ex(
                        &format!("{label}: {value}  (normal {normal})"),
                        nb.x + 24.0,
                        ty,
                        TextParams {
                            font: ui.font("mono"),
                            font_size: 14,
                            color: ui.theme.warning,
                            ..Default::default()
                        },
                    );
                    ty += 20.0;
                }
            }

            if self.recovery_inspected && self.recovery_cause.is_none() {
                for (i, rect) in self.cause_rects().iter().enumerate() {
                    let hovered = rect.contains(mouse_pos());
                    plate(*rect, 10.0, if hovered { PAPER } else { INK }, 3.0);
                    draw_text_ex(
                        Self::fault_causes(self.recovery_fault)[i],
                        rect.x + 14.0,
                        rect.center().y + 6.0,
                        TextParams {
                            font: ui.font("condensed"),
                            font_size: 20,
                            color: if hovered { INK } else { PAPER },
                            ..Default::default()
                        },
                    );
                }
                ty = self.cause_rects()[2].bottom() + 28.0;
            } else if self.recovery_cause.is_some() {
                match self.recovery_fault {
                    1 => {
                        let (wipe, paste, curve) = self.fault1_rects();
                        for (r, label, done) in [
                            (wipe, "Hold: Wipe", self.wipe_hold >= 1.0),
                            (paste, "Hold: Paste dot", self.paste_done),
                        ] {
                            plate(r, 10.0, if done { ui.theme.success } else { INK }, 3.0);
                            let d = measure_text(label, ui.font("condensed-bold"), 18, 1.0);
                            draw_text_ex(
                                label,
                                r.center().x - d.width / 2.0,
                                r.center().y + 6.0,
                                TextParams {
                                    font: ui.font("condensed-bold"),
                                    font_size: 18,
                                    color: PAPER,
                                    ..Default::default()
                                },
                            );
                        }
                        plate(
                            curve,
                            10.0,
                            if self.fan_curve_raised {
                                ui.theme.success
                            } else {
                                INK
                            },
                            3.0,
                        );
                        draw_text_ex(
                            "Raise fan curve (temporary)",
                            curve.x + 14.0,
                            curve.center().y + 6.0,
                            TextParams {
                                font: ui.font("condensed"),
                                font_size: 19,
                                color: PAPER,
                                ..Default::default()
                            },
                        );
                        draw_text_ex(
                            &format!(
                                "Wipe {:.1}s    Screws: {}/4",
                                self.wipe_hold.min(1.0),
                                self.screws_clicked.iter().filter(|s| **s).count()
                            ),
                            nb.x + 24.0,
                            curve.bottom() + 26.0,
                            TextParams {
                                font: ui.font("mono"),
                                font_size: 15,
                                color: ui.theme.text_secondary,
                                ..Default::default()
                            },
                        );
                        ty = curve.bottom() + 48.0;
                    }
                    3 => {
                        let (clock, boot, restore) = self.fault3_rects();
                        for (r, label, done) in [
                            (clock, "Set clock", self.clock_set),
                            (boot, "HaliadeSYS first", self.boot_first),
                        ] {
                            plate(r, 10.0, if done { ui.theme.success } else { INK }, 3.0);
                            draw_text_ex(
                                label,
                                r.x + 14.0,
                                r.center().y + 6.0,
                                TextParams {
                                    font: ui.font("condensed-bold"),
                                    font_size: 19,
                                    color: PAPER,
                                    ..Default::default()
                                },
                            );
                        }
                        plate(
                            restore,
                            10.0,
                            if self.generation_restored {
                                ui.theme.success
                            } else {
                                INK
                            },
                            3.0,
                        );
                        draw_text_ex(
                            "Restore generation 1 (temporary)",
                            restore.x + 14.0,
                            restore.center().y + 6.0,
                            TextParams {
                                font: ui.font("condensed"),
                                font_size: 18,
                                color: PAPER,
                                ..Default::default()
                            },
                        );
                        if self.cell_swapped {
                            draw_text_ex(
                                "Cell swapped.",
                                nb.x + 24.0,
                                restore.bottom() + 24.0,
                                TextParams {
                                    font: ui.font("regular"),
                                    font_size: 16,
                                    color: ui.theme.success,
                                    ..Default::default()
                                },
                            );
                        }
                        ty = restore.bottom() + 48.0;
                    }
                    2 => {
                        let slot = self.fault2_rect();
                        plate(
                            slot,
                            10.0,
                            if self.ram_moved_slot {
                                ui.theme.success
                            } else {
                                INK
                            },
                            3.0,
                        );
                        draw_text_ex(
                            "Move module to slot 2",
                            slot.x + 14.0,
                            slot.center().y + 6.0,
                            TextParams {
                                font: ui.font("condensed"),
                                font_size: 19,
                                color: PAPER,
                                ..Default::default()
                            },
                        );
                        ty = slot.bottom() + 28.0;
                        draw_wrapped(
                            ui,
                            Self::fix_hint(self.recovery_fault),
                            nb.x + 24.0,
                            &mut ty,
                            17,
                            ui.theme.text_primary,
                        );
                    }
                    _ => {
                        draw_wrapped(
                            ui,
                            Self::fix_hint(self.recovery_fault),
                            nb.x + 24.0,
                            &mut ty,
                            17,
                            ui.theme.text_primary,
                        );
                    }
                }
            }

            if !self.recovery_feedback.is_empty() {
                let mut fy = ty.min(Self::test_rect().y - 12.0);
                draw_wrapped(
                    ui,
                    &self.recovery_feedback.clone(),
                    nb.x + 24.0,
                    &mut fy,
                    16,
                    ui.theme.warning,
                );
            }
        }

        let test = Self::test_rect();
        let (label, active) = if self.recovery_fault >= 4 {
            ("Power on", self.panel_on)
        } else {
            ("Test", self.recovery_cause.is_some())
        };
        let hovered = test.contains(mouse_pos());
        plate(test, 12.0, if active && hovered { PAPER } else { INK }, 3.0);
        let d = measure_text(label, ui.font("condensed-bold"), 24, 1.0);
        draw_text_ex(
            label,
            test.center().x - d.width / 2.0,
            test.center().y + 8.0,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: 24,
                color: if active && hovered { INK } else { PAPER },
                ..Default::default()
            },
        );

        // Haliade health tag on the disk (never changes)
        let tag = Rect::new(
            case_r.x + case_r.w - 220.0,
            case_r.bottom() - 52.0,
            196.0,
            36.0,
        );
        plate(tag, 8.0, ui.theme.success, 2.0);
        let td = measure_text("Haliade: healthy", ui.font("condensed-bold"), 17, 1.0);
        draw_text_ex(
            "Haliade: healthy",
            tag.center().x - td.width / 2.0,
            tag.center().y + 6.0,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: 17,
                color: INK,
                ..Default::default()
            },
        );

        self.draw_message_log_h(
            ui,
            0.0,
            Rect::new(40.0, screen_height() - 170.0, screen_width() - 80.0, 150.0),
        );
    }

    fn update_desktop(&mut self, dt: f32, audio: &mut AudioManager, save_data: &mut SaveData) {
        self.step_timer += dt;
        if self.ending {
            if self.step_timer > 5.0 {
                self.complete_installation(save_data);
            }
        } else if self.step_timer > 3.0 {
            self.current_step = InstallationStep::DellIncident;
            self.step_timer = 0.0;
            self.incident_timer = 0.0;
            self.dell_incident_phase = DellIncidentPhase::FansSpin;
            self.glitch_intensity = 0.0;
            self.setup_dell_incident_messages();
            audio.play_sound("fan_spin");
        }
    }

    fn draw_desktop(&self, assets: &AssetManager, ui: &UiManager) {
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            ui.theme.background,
        );
        let monitor = Rect::new(80.0, 110.0, 660.0, 420.0);
        plate(monitor, 16.0, crate::ui::PANEL, 3.0);

        let hostname = self
            .config_options
            .first()
            .map(|c| c.value.clone())
            .unwrap_or_else(|| "haliade".to_string());
        let mut lines: Vec<String> = Vec::new();
        if self.ending {
            if self.step_timer > 0.8 {
                lines.push("POST... OK".to_string());
            }
            if self.step_timer > 1.8 {
                lines.push("Limine -> OpenRC".to_string());
            }
            if self.step_timer > 2.8 {
                lines.push(format!("{hostname} login:"));
            }
            if self.step_timer > 3.4 {
                let total: i32 = self.fault_quality.iter().sum();
                let rating = if total >= 7 {
                    "Hardware rating: factory fresh (allegedly)."
                } else if total >= 5 {
                    "Hardware rating: running. Mostly."
                } else {
                    "Hardware rating: held together by optimism."
                };
                lines.push(rating.to_string());
                if self.fault_quality.iter().any(|q| *q == 1) {
                    lines.push("Workaround status: active. Do not jank the chassis.".to_string());
                }
            }
            if self.step_timer > 3.8 {
                let full = "system: fine. hardware: we don't talk about it.";
                let n = (((self.step_timer - 3.8) * 30.0) as usize).min(full.chars().count());
                lines.push(full.chars().take(n).collect());
            }
            if lines.is_empty() {
                lines.push("Power on...".to_string());
            }
        } else {
            lines.push("Installation complete.".to_string());
            lines.push("The desktop is calm. For now.".to_string());
        }
        for (i, line) in lines.iter().enumerate() {
            draw_text_ex(
                line,
                monitor.x + 28.0,
                monitor.y + 56.0 + i as f32 * 34.0,
                TextParams {
                    font: ui.font("mono"),
                    font_size: 19,
                    color: if i + 1 == lines.len() && self.ending {
                        ui.theme.success
                    } else {
                        ui.theme.text_primary
                    },
                    ..Default::default()
                },
            );
        }

        // the tower, smiling calmly at the right
        assets.draw_dell_sprite(
            crate::game::garage::DellModel::Classic,
            crate::assets::DellMood::Calm,
            vec2(screen_width() - 240.0, screen_height() / 2.0),
            vec2(190.0, 283.0),
            0.0,
            Color::new(1.0, 1.0, 1.0, 1.0),
        );
        if self.ending {
            let t = "HaliadeSYS is running. The Dell has opinions.";
            let d = measure_text(t, ui.font("regular"), 18, 1.0);
            draw_text_ex(
                t,
                screen_width() / 2.0 - d.width / 2.0,
                screen_height() - 60.0,
                TextParams {
                    font: ui.font("regular"),
                    font_size: 18,
                    color: ui.theme.text_secondary,
                    ..Default::default()
                },
            );
        }
    }

    fn skip_rects() -> [Rect; 3] {
        let cx = screen_width() / 2.0;
        let cy = screen_height() / 2.0;
        [
            Rect::new(cx - 210.0, cy - 84.0, 420.0, 56.0),
            Rect::new(cx - 210.0, cy - 16.0, 420.0, 56.0),
            Rect::new(cx - 210.0, cy + 52.0, 420.0, 56.0),
        ]
    }

    fn update_skip_menu(
        &mut self,
        audio: &mut AudioManager,
        save_data: &mut SaveData,
        settings: &Settings,
    ) {
        if settings.controls.menu_key.pressed() {
            self.skip_menu = false;
            return;
        }
        let mouse = mouse_pos();
        let rects = Self::skip_rects();
        if !is_mouse_button_released(MouseButton::Left) {
            return;
        }
        let Some(idx) = rects.iter().position(|r| r.contains(mouse)) else {
            return;
        };
        self.skip_menu = false;
        audio.play_sound("menu_select");
        match idx {
            0 => {
                // skip this moment
                match self.current_step {
                    InstallationStep::DellIncident => self.incident_timer = 16.5,
                    InstallationStep::Installation => self.step_progress = 1.0,
                    _ => self.advance_message(audio),
                }
            }
            1 => {
                // skip this act
                match self.current_step {
                    InstallationStep::DellIncident => self.go_recovery(),
                    InstallationStep::Recovery => {
                        self.panel_on = true;
                        self.ending = true;
                        self.current_step = InstallationStep::Desktop;
                        self.step_timer = 0.0;
                    }
                    _ => {
                        self.current_step = InstallationStep::DellIncident;
                        self.step_timer = 0.0;
                        self.incident_timer = 0.0;
                        self.dell_incident_phase = DellIncidentPhase::FansSpin;
                        self.glitch_intensity = 0.0;
                        self.setup_dell_incident_messages();
                    }
                }
            }
            _ => {
                // skip the whole story: menu opens, no story rewards
                save_data.set_installation_skipped();
                self.current_step = InstallationStep::Complete;
                self.step_timer = 0.0;
            }
        }
    }

    fn draw_skip_menu(&self, ui: &UiManager) {
        use crate::ui::{plate, INK, PAPER};
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(INK.r, INK.g, INK.b, 0.7),
        );
        let labels = ["Skip this moment", "Skip this act", "Skip the whole story"];
        for (i, rect) in Self::skip_rects().iter().enumerate() {
            let hovered = rect.contains(mouse_pos());
            plate(*rect, 12.0, if hovered { PAPER } else { INK }, 3.0);
            let d = measure_text(labels[i], ui.font("condensed-bold"), 22, 1.0);
            draw_text_ex(
                labels[i],
                rect.center().x - d.width / 2.0,
                rect.center().y + 7.0,
                TextParams {
                    font: ui.font("condensed-bold"),
                    font_size: 22,
                    color: if hovered { INK } else { PAPER },
                    ..Default::default()
                },
            );
        }
        let hint = "Skipping the story unlocks the menu without story rewards.";
        let d = measure_text(hint, ui.font("regular"), 15, 1.0);
        draw_text_ex(
            hint,
            screen_width() / 2.0 - d.width / 2.0,
            screen_height() / 2.0 + 140.0,
            TextParams {
                font: ui.font("regular"),
                font_size: 15,
                color: ui.theme.text_secondary,
                ..Default::default()
            },
        );
    }

    fn complete_installation(&mut self, save_data: &mut SaveData) {
        save_data.set_installation_complete();
        self.current_step = InstallationStep::Complete;
        self.step_timer = 0.0;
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
            InstallationStep::Recovery => self.draw_recovery(assets, ui),
            InstallationStep::Desktop => self.draw_desktop(assets, ui),
            InstallationStep::Complete => self.draw_complete(assets, ui),
            _ => self.draw_dell_boot(assets, ui, glitch),
        }

        if self.show_skip && self.current_step != InstallationStep::Complete {
            self.skip_button.draw(&ui.theme, ui.font("bold"), 14.0);
        }

        // verb prompt for the manual media message
        if self.current_step == InstallationStep::InstallationMedia
            && self.message_index < self.messages.len()
            && !self.messages[self.message_index].auto_advance
        {
            let rect = Rect::new(
                screen_width() / 2.0 - 140.0,
                screen_height() - 270.0,
                280.0,
                48.0,
            );
            crate::ui::plate(rect, 12.0, ui.theme.primary, 3.0);
            let t = "Boot from USB";
            let d = measure_text(t, ui.font("condensed-bold"), 22, 1.0);
            draw_text_ex(
                t,
                rect.center().x - d.width / 2.0,
                rect.center().y + 7.0,
                TextParams {
                    font: ui.font("condensed-bold"),
                    font_size: 22,
                    color: crate::ui::text_on_color(ui.theme.primary),
                    ..Default::default()
                },
            );
        }

        if self.skip_menu {
            self.draw_skip_menu(ui);
        }
    }

    fn draw_dell_boot(&self, assets: &AssetManager, ui: &UiManager, glitch: f32) {
        self.draw_message_log(ui, glitch);
        self.draw_dell_logo(assets, ui, glitch);
        if !self.power_on {
            let p = Self::power_rect();
            crate::ui::plate(p, 8.0, ui.theme.primary, 3.0);
            let rect = Rect::new(p.x - 42.0, p.y + 44.0, 120.0, 40.0);
            crate::ui::plate(rect, 10.0, crate::ui::INK, 3.0);
            let t = "Press power";
            let d = measure_text(t, ui.font("condensed-bold"), 19, 1.0);
            draw_text_ex(
                t,
                rect.center().x - d.width / 2.0,
                rect.center().y + 6.0,
                TextParams {
                    font: ui.font("condensed-bold"),
                    font_size: 19,
                    color: crate::ui::PAPER,
                    ..Default::default()
                },
            );
        }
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
        if self.message_index >= self.messages.len() - 1 {
            self.next_button.draw(&ui.theme, ui.font("bold"), 18.0);
        }
    }

    fn draw_installation(&self, _assets: &AssetManager, ui: &UiManager, glitch: f32) {
        self.draw_message_log(ui, glitch);

        let bar_w = 500.0;
        let bar_h = 30.0;
        let x = screen_width() / 2.0 - bar_w / 2.0;
        // sit in the content region just above the console
        let y = StageLayout::new().content_bottom - bar_h - 8.0;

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
        // same invisible-button bug as the disk screen had. draw the plate.
        if self.message_index >= self.messages.len() {
            self.next_button
                .draw(&ui.theme, ui.font("condensed-bold"), 18.0);
        }
    }

    fn draw_dell_incident(&self, assets: &AssetManager, ui: &UiManager, glitch: f32) {
        self.draw_message_log(ui, glitch);
        self.draw_incident_effects(assets, ui, glitch);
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
        self.draw_message_log_h(ui, glitch, StageLayout::new().log);
    }

    fn draw_message_log_h(&self, ui: &UiManager, glitch: f32, log: Rect) {
        let log_y = log.y;
        let log_h = log.h;
        let log_x = log.x;
        let log_w = log.w;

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

        let visible_count = (((log_h - 28.0) / 22.0) as usize).max(1);
        // include the current (typing) message: newest line always visible
        let end = (self.message_index + 1).min(self.messages.len());
        let start = end.saturating_sub(visible_count);

        for i in start..end {
            let msg = &self.messages[i];
            let line_y = log_y + 15.0 + (i - start) as f32 * 22.0;
            let prefix = format!("[{}] ", msg.speaker);
            let full_text = format!("{}{}", prefix, msg.text);

            let display_text: String =
                if i == self.message_index && self.message_index < self.messages.len() {
                    // cut by chars, never bytes. byte slicing panicked on the fancy quotes once.
                    let n = (self.typing_effect as usize).min(full_text.chars().count());
                    full_text.chars().take(n).collect()
                } else {
                    full_text
                };
            let display_text = &display_text;

            let glitch_color = if glitch > 0.0
                && !self.flashing_reduction
                && rand::gen_range(0.0, 1.0) < glitch * 0.1
            {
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
        use crate::ui::{plate, INK, PAPER, SILVER};
        let cx = screen_width() / 2.0;

        let secure_rect = Rect::new(cx - 260.0, screen_height() / 2.0 - 120.0, 520.0, 44.0);
        let secure_hovered = secure_rect.contains(mouse_pos());
        plate(
            secure_rect,
            10.0,
            if secure_hovered { SILVER } else { INK },
            3.0,
        );
        let secure_text = format!(
            "Secure Boot: {}",
            if self.bios_secure_boot {
                "Enabled"
            } else {
                "Disabled"
            }
        );
        draw_text_ex(
            &secure_text,
            secure_rect.x + 16.0,
            secure_rect.center().y + 6.0,
            TextParams {
                font: ui.font("condensed"),
                font_size: 20,
                color: if secure_hovered { INK } else { PAPER },
                ..Default::default()
            },
        );

        draw_text_ex(
            "Boot order (click USB to move it first)",
            cx - 260.0,
            screen_height() / 2.0 - 76.0,
            TextParams {
                font: ui.font("regular"),
                font_size: 15,
                color: ui.theme.text_secondary,
                ..Default::default()
            },
        );
        for (i, entry) in self.boot_order.iter().enumerate() {
            let rect = Rect::new(
                cx - 260.0,
                screen_height() / 2.0 - 60.0 + i as f32 * 48.0,
                520.0,
                40.0,
            );
            let is_usb = *entry == "USB";
            let hovered = rect.contains(mouse_pos());
            plate(rect, 8.0, if hovered { SILVER } else { INK }, 3.0);
            let label = format!("{}. {}", i + 1, entry);
            draw_text_ex(
                &label,
                rect.x + 16.0,
                rect.center().y + 6.0,
                TextParams {
                    font: ui.font("mono"),
                    font_size: 17,
                    color: if hovered {
                        INK
                    } else if is_usb {
                        ui.theme.success
                    } else {
                        PAPER
                    },
                    ..Default::default()
                },
            );
        }

        // confirm plate (drawn dim until both settings are right)
        let ready = !self.bios_secure_boot && self.boot_order.first() == Some(&"USB");
        if ready {
            self.next_button
                .draw(&ui.theme, ui.font("condensed-bold"), 19.0);
        } else {
            let rect = self.next_button.rect;
            plate(rect, 10.0, INK, 3.0);
            let label = "Save & boot from USB";
            let d = measure_text(label, ui.font("condensed-bold"), 19, 1.0);
            draw_text_ex(
                label,
                rect.center().x - d.width / 2.0,
                rect.center().y + 6.0,
                TextParams {
                    font: ui.font("condensed-bold"),
                    font_size: 19,
                    color: ui.theme.text_disabled,
                    ..Default::default()
                },
            );
        }
    }

    fn draw_disk_ui(&self, _assets: &AssetManager, ui: &UiManager, _glitch: f32) {
        use crate::ui::{plate, INK, PAPER};
        // the disk is a plate now; invisible buttons are how we got here
        let rect = Self::disk_entry_rect();
        let hovered = rect.contains(mouse_pos());
        plate(rect, 10.0, if hovered { PAPER } else { INK }, 3.0);
        let label = "/dev/nvme0n1  [256GB]  [DELL NVMe]";
        let d = measure_text(label, ui.font("mono"), 16, 1.0);
        draw_text_ex(
            label,
            rect.center().x - d.width / 2.0,
            rect.center().y + 5.0,
            TextParams {
                font: ui.font("mono"),
                font_size: 16,
                color: if hovered { INK } else { ui.theme.primary },
                ..Default::default()
            },
        );
        if self.disk_confirmed {
            self.next_button
                .draw(&ui.theme, ui.font("condensed-bold"), 18.0);
        } else if self.message_index >= self.messages.len() {
            let hint = "Click the disk to select it";
            let hd = measure_text(hint, ui.font("regular"), 15, 1.0);
            draw_text_ex(
                hint,
                rect.center().x - hd.width / 2.0,
                rect.y - 12.0,
                TextParams {
                    font: ui.font("regular"),
                    font_size: 15,
                    color: ui.theme.text_secondary,
                    ..Default::default()
                },
            );
        }
    }

    fn draw_config_options(&self, ui: &UiManager, _glitch: f32) {
        use crate::ui::{plate, INK, PAPER, SILVER};
        for (i, opt) in self.config_options.iter().enumerate() {
            let rect = Self::config_row_rect(i);
            let selected = i == self.selected_config;
            let hovered = rect.contains(mouse_pos());
            plate(
                rect,
                10.0,
                if selected || hovered { SILVER } else { INK },
                3.0,
            );
            let tc = if selected || hovered { INK } else { PAPER };
            draw_text_ex(
                &opt.label,
                rect.x + 16.0,
                rect.center().y + 6.0,
                TextParams {
                    font: ui.font("condensed"),
                    font_size: 19,
                    color: tc,
                    ..Default::default()
                },
            );
            let val = format!("< {} >", opt.value);
            let dims = measure_text(&val, ui.font("mono"), 16, 1.0);
            draw_text_ex(
                &val,
                rect.right() - 16.0 - dims.width,
                rect.center().y + 5.0,
                TextParams {
                    font: ui.font("mono"),
                    font_size: 16,
                    color: if selected || hovered {
                        INK
                    } else {
                        ui.theme.primary
                    },
                    ..Default::default()
                },
            );
        }
        if self.message_index >= self.messages.len() {
            self.next_button
                .draw(&ui.theme, ui.font("condensed-bold"), 19.0);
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

        let motion_scale = if self.reduced_motion { 0.0 } else { 1.0 };
        let shake_x = (self.animation_timer * 50.0).sin() * glitch * 20.0 * motion_scale;
        let shake_y = (self.animation_timer * 30.0).cos() * glitch * 10.0 * motion_scale;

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
            if self.flashing_reduction {
                break;
            }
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

        // BIOS confirm is gated on Secure Boot off + USB first
        let mut m = InstallationMission::new();
        m.current_step = InstallationStep::BiosEntry;
        m.messages = vec![msg("only", 0.1, true)];
        m.message_index = 1;
        assert!(!m.bios_ready());
        m.update_bios_entry(0.016, &mut audio, &settings);
        assert_eq!(m.current_step, InstallationStep::BiosEntry);
        m.bios_secure_boot = false;
        m.boot_order = vec!["USB", "NVMe", "Network"];
        assert!(m.bios_ready());

        // repair quality: permanent vs temporary paths per fault
        let mut r = InstallationMission::new();
        r.recovery_fault = 0;
        assert_eq!(r.fault_quality(), 0);
        r.fan_air_hold = 1.6;
        assert_eq!(r.fault_quality(), 1); // air alone is temporary
        r.fan_clips = 3;
        r.fan_puffs = 3;
        assert_eq!(r.fault_quality(), 2);
        r.recovery_fault = 3;
        r.generation_restored = true;
        assert_eq!(r.fault_quality(), 1); // restored generation is a workaround
        r.cell_swapped = true;
        r.clock_set = true;
        r.boot_first = true;
        assert_eq!(r.fault_quality(), 2);

        // regression: buttons used to sit at fixed offsets over the text block
        let mut m = InstallationMission::new();
        for fault in 0..4 {
            m.recovery_fault = fault;
            m.recovery_inspected = true;
            m.recovery_cause = None;
            let tb = m.text_bottom();
            for rect in m.cause_rects() {
                assert!(rect.y + 22.0 >= tb, "cause button over text, fault {fault}");
                assert!(rect.bottom() <= InstallationMission::test_rect().y - 30.0);
            }
            m.recovery_cause = Some(0);
            let rects: Vec<Rect> = match fault {
                1 => {
                    let (a, b, c) = m.fault1_rects();
                    vec![a, b, c]
                }
                2 => vec![m.fault2_rect()],
                3 => {
                    let (a, b, c) = m.fault3_rects();
                    vec![a, b, c]
                }
                _ => vec![],
            };
            for rect in rects {
                assert!(rect.y + 22.0 >= tb, "fix button over text, fault {fault}");
                assert!(rect.bottom() <= InstallationMission::test_rect().y - 30.0);
            }
        }
    }
}
