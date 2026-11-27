use crate::types::*;
use eframe::egui;
use egui::Color32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HotkeyField {
    MouseNavigate,
    PauseResume,
    Quit,
}

pub struct SettingsScreen {
    show_advanced: bool,
    capturing_hotkey: Option<HotkeyField>,
    hotkey_selected: Option<HotkeyField>,
}

impl SettingsScreen {
    pub fn new() -> Self {
        Self {
            show_advanced: false,
            capturing_hotkey: None,
            hotkey_selected: None,
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, state: &mut AppState) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.add_space(16.0);

            ui.heading(egui::RichText::new("Settings").size(28.0).strong());
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new("Configure Aimllama to your preferences")
                    .size(14.0)
                    .color(Color32::from_rgb(140, 140, 160)),
            );

            ui.add_space(24.0);
            ui.separator();
            ui.add_space(16.0);

            // Video Settings
            self.show_video_settings(ui, state);

            ui.add_space(24.0);
            ui.separator();
            ui.add_space(16.0);

            // Audio Settings
            self.show_audio_settings(ui, state);

            ui.add_space(24.0);
            ui.separator();
            ui.add_space(16.0);

            // Display Settings
            self.show_display_settings(ui, state);

            ui.add_space(24.0);
            ui.separator();
            ui.add_space(16.0);

            // Connection Settings
            self.show_connection_settings(ui, state);

            ui.add_space(24.0);
            ui.separator();
            ui.add_space(16.0);

            // Appearance Settings
            self.show_appearance_settings(ui, state);

            ui.add_space(24.0);
            ui.separator();
            ui.add_space(16.0);

            // Advanced Settings
            self.show_advanced_settings(ui, state);

            ui.add_space(24.0);
            ui.separator();
            ui.add_space(16.0);

            // Hotkey Settings
            self.show_hotkey_settings(ui, state, ui.ctx());

            ui.add_space(24.0);
            ui.separator();
            ui.add_space(16.0);

            // About section
            self.show_about(ui, state);
        });
    }

    fn show_section_header(&self, ui: &mut egui::Ui, icon: &str, title: &str) {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(icon).size(20.0));
            ui.label(egui::RichText::new(title).size(18.0).strong());
        });
        ui.add_space(12.0);
    }

    fn show_video_settings(&self, ui: &mut egui::Ui, state: &mut AppState) {
        self.show_section_header(ui, "🎬", "Video");

        egui::Grid::new("video_settings")
            .num_columns(2)
            .spacing([12.0, 10.0])
            .show(ui, |ui| {
                ui.label("Bitrate:");
                ui.horizontal(|ui| {
                    ui.add(
                        egui::DragValue::new(&mut state.settings.video_bitrate)
                            .speed(100_000.0)
                            .suffix(" bps")
                            .range(1_000_000..=50_000_000),
                    );
                    ui.add(
                        egui::Slider::new(
                            &mut state.settings.video_bitrate,
                            1_000_000..=50_000_000,
                        )
                        .text(""),
                    )
                    .on_hover_text("Video bitrate in bits per second");
                });
                ui.end_row();

                ui.label("Frame Rate:");
                ui.add(egui::Slider::new(&mut state.settings.video_fps, 15..=120).suffix(" FPS"));
                ui.end_row();

                ui.label("Resolution:");
                egui::ComboBox::from_id_salt("video_resolution")
                    .selected_text(format!("{:?}", state.settings.video_resolution))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut state.settings.video_resolution,
                            VideoResolution::Auto,
                            "Auto",
                        );
                        ui.selectable_value(
                            &mut state.settings.video_resolution,
                            VideoResolution::Res720p,
                            "720p (1280×720)",
                        );
                        ui.selectable_value(
                            &mut state.settings.video_resolution,
                            VideoResolution::Res1080p,
                            "1080p (1920×1080)",
                        );
                        ui.selectable_value(
                            &mut state.settings.video_resolution,
                            VideoResolution::Res1440p,
                            "1440p (2560×1440)",
                        );
                        ui.selectable_value(
                            &mut state.settings.video_resolution,
                            VideoResolution::Res4K,
                            "4K (3840×2160)",
                        );
                    });
                ui.end_row();

                ui.label("Low Latency Mode:");
                ui.checkbox(
                    &mut state.settings.low_latency_mode,
                    "Enable low latency mode (reduces buffer)",
                );
                ui.end_row();
            });
    }

    fn show_audio_settings(&self, ui: &mut egui::Ui, state: &mut AppState) {
        self.show_section_header(ui, "🔊", "Audio");

        egui::Grid::new("audio_settings")
            .num_columns(2)
            .spacing([12.0, 10.0])
            .show(ui, |ui| {
                ui.label("Audio Enabled:");
                ui.checkbox(&mut state.settings.audio_enabled, "");
                ui.end_row();

                ui.label("Bitrate:");
                ui.add(
                    egui::Slider::new(&mut state.settings.audio_bitrate, 64_000..=320_000)
                        .suffix(" bps")
                        .logarithmic(true),
                );
                ui.end_row();
            });
    }

    fn show_display_settings(&self, ui: &mut egui::Ui, state: &mut AppState) {
        self.show_section_header(ui, "🖥️", "Display");

        egui::Grid::new("display_settings")
            .num_columns(2)
            .spacing([12.0, 10.0])
            .show(ui, |ui| {
                ui.label("Show Touch Indicators:");
                ui.checkbox(&mut state.settings.show_touch_indicators, "");
                ui.end_row();

                ui.label("Show Key Positions:");
                ui.checkbox(&mut state.settings.show_key_positions, "");
                ui.end_row();
            });
    }

    fn show_connection_settings(&self, ui: &mut egui::Ui, state: &mut AppState) {
        self.show_section_header(ui, "🔗", "Connection");

        egui::Grid::new("connection_settings")
            .num_columns(2)
            .spacing([12.0, 10.0])
            .show(ui, |ui| {
                ui.label("Auto Connect:");
                ui.checkbox(
                    &mut state.settings.auto_connect,
                    "Automatically connect to last paired device",
                );
                ui.end_row();

                ui.label("Wireless Debugging:");
                ui.label("Requires Pro subscription and initial USB pairing");
                ui.end_row();
            });
    }

    fn show_appearance_settings(&self, ui: &mut egui::Ui, state: &mut AppState) {
        self.show_section_header(ui, "🎨", "Appearance");

        egui::Grid::new("appearance_settings")
            .num_columns(2)
            .spacing([12.0, 10.0])
            .show(ui, |ui| {
                ui.label("Theme:");
                egui::ComboBox::from_id_salt("theme")
                    .selected_text(format!("{:?}", state.settings.theme))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut state.settings.theme, Theme::Dark, "Dark");
                        ui.selectable_value(&mut state.settings.theme, Theme::Light, "Light");
                        ui.selectable_value(&mut state.settings.theme, Theme::System, "System");
                    });
                ui.end_row();

                ui.label("Language:");
                egui::ComboBox::from_id_salt("language")
                    .selected_text(format!("{:?}", state.settings.language))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut state.settings.language,
                            Language::English,
                            "English",
                        );
                        ui.selectable_value(
                            &mut state.settings.language,
                            Language::Russian,
                            "Русский",
                        );
                        ui.selectable_value(
                            &mut state.settings.language,
                            Language::Spanish,
                            "Español",
                        );
                        ui.selectable_value(
                            &mut state.settings.language,
                            Language::Chinese,
                            "中文",
                        );
                        ui.selectable_value(
                            &mut state.settings.language,
                            Language::Japanese,
                            "日本語",
                        );
                        ui.selectable_value(
                            &mut state.settings.language,
                            Language::Korean,
                            "한국어",
                        );
                    });
                ui.end_row();
            });
    }

    fn show_advanced_settings(&mut self, ui: &mut egui::Ui, state: &mut AppState) {
        self.show_section_header(ui, "⚙️", "Advanced");

        ui.horizontal(|ui| {
            if ui
                .add_sized(
                    [140.0, 32.0],
                    egui::Button::new(if self.show_advanced {
                        "▼ Hide Advanced"
                    } else {
                        "▶ Show Advanced"
                    }),
                )
                .clicked()
            {
                self.show_advanced = !self.show_advanced;
            }
        });

        if self.show_advanced {
            ui.add_space(8.0);

            egui::Grid::new("advanced_settings")
                .num_columns(2)
                .spacing([12.0, 10.0])
                .show(ui, |ui| {
                    ui.label("Check for Updates:");
                    ui.checkbox(&mut state.settings.check_updates, "");
                    ui.end_row();

                    ui.label("Telemetry:");
                    ui.checkbox(&mut state.settings.telemetry, "Send anonymous usage data");
                    ui.end_row();

                    ui.label("Data Directory:");
                    ui.label(
                        directories::ProjectDirs::from("com", "aimllama", "Aimllama")
                            .map(|dirs| dirs.data_dir().display().to_string())
                            .unwrap_or_else(|| "Unknown".to_string()),
                    );
                    ui.end_row();

                    ui.label("Log Files:");
                    ui.horizontal(|ui| {
                        if ui
                            .add_sized([120.0, 32.0], egui::Button::new("📂 Open Log Folder"))
                            .clicked()
                        {
                            // Open log folder
                        }
                        if ui
                            .add_sized([120.0, 32.0], egui::Button::new("🗑 Clear Logs"))
                            .clicked()
                        {
                            // Clear logs
                        }
                    });
                    ui.end_row();
                });
        }
    }

    fn show_about(&self, ui: &mut egui::Ui, _state: &AppState) {
        self.show_section_header(ui, "ℹ️", "About");

        egui::Frame::none()
            .fill(Color32::from_rgb(22, 22, 28))
            .stroke(egui::Stroke::new(1.0, Color32::from_rgb(40, 40, 60)))
            .corner_radius(12.0)
            .inner_margin(egui::Margin::symmetric(24.0, 20.0))
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(
                        egui::RichText::new("Aimllama")
                            .size(24.0)
                            .strong()
                            .color(Color32::from_rgb(0, 180, 255)),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new("Version 1.1.9")
                            .size(14.0)
                            .color(Color32::from_rgb(140, 140, 160)),
                    );
                    ui.add_space(16.0);

                    ui.separator();
                    ui.add_space(16.0);

                    // Keyboard shortcuts help overlay
                    ui.label(
                        egui::RichText::new("Keyboard Shortcuts:")
                            .size(16.0)
                            .strong(),
                    );
                    ui.add_space(8.0);
                    let shortcuts = vec![
                        ("F7", "Mouse Navigate"),
                        ("F8", "Pause/Resume"),
                        ("Esc", "Quit / Close"),
                        ("Space", "Mouse Aim"),
                        ("Ctrl + Z", "Undo Layout"),
                    ];
                    for (key, action) in shortcuts {
                        ui.label(egui::RichText::new(format!("{} → {}", key, action))
                            .size(12.0)
                            .color(Color32::from_rgb(160, 160, 180)));
                    }

                    ui.add_space(16.0);
                    ui.separator();
                    ui.add_space(16.0);

                    ui.label(
                        egui::RichText::new(
                            "Turn your keyboard, mouse and controller into touches on your phone",
                        )
                        .size(13.0)
                        .color(Color32::from_rgb(160, 160, 180))
                        .multiline()
                        .wrap(),
                    );

                    ui.add_space(16.0);
                    ui.separator();
                    ui.add_space(16.0);

                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("🌐 ").size(14.0));
                        ui.hyperlink_to("aimllama.com", "https://aimllama.com");
                        ui.add_space(24.0);
                        ui.label(egui::RichText::new("📧 ").size(14.0));
                        ui.hyperlink_to("support@aimllama.com", "mailto:support@aimllama.com");
                        ui.add_space(24.0);
                        ui.label(egui::RichText::new("🐙 ").size(14.0));
                        ui.hyperlink_to("GitHub", "https://github.com/aimllama");
                    });

                    ui.add_space(16.0);
                    ui.separator();
                    ui.add_space(16.0);

                    ui.label(
                        egui::RichText::new("Built with Rust + egui/eframe")
                            .size(12.0)
                            .color(Color32::from_rgb(100, 100, 120)),
                    );
                    ui.label(
                        egui::RichText::new("Uses scrcpy for screen mirroring")
                            .size(12.0)
                            .color(Color32::from_rgb(100, 100, 120)),
                    );
                    ui.label(
                        egui::RichText::new("Fonts: Manrope, JetBrains Mono, Sora")
                            .size(12.0)
                            .color(Color32::from_rgb(100, 100, 120)),
                    );
                });
            });
    }

    fn show_hotkey_settings(&mut self, ui: &mut egui::Ui, state: &mut AppState, ctx: &egui::Context) {
    // Handle key capture
    if let Some(field) = self.capturing_hotkey {
        ctx.input(|i| {
            for event in &i.events {
                if let egui::Event::Key { key, pressed: true, .. } = event {
                    let key_str = format!("{:?}", key);
                    match field {
                        HotkeyField::MouseNavigate => state.settings.hotkey_mouse_navigate = key_str,
                        HotkeyField::PauseResume => state.settings.hotkey_pause_resume = key_str,
                        HotkeyField::Quit => state.settings.hotkey_quit = key_str,
                    }
                    self.capturing_hotkey = None;
                }
            }
        });
    }

    // Visual feedback and selection
    self.show_section_header(ui, "⌨️", "Hotkeys");

    // Handle key capture
    if let Some(field) = self.capturing_hotkey {
        ctx.input(|i| {
            for event in &i.events {
                if let egui::Event::Key { key, pressed: true, .. } = event {
                    let key_str = format!("{:?}", key);
                    match field {
                        HotkeyField::MouseNavigate => state.settings.hotkey_mouse_navigate = key_str,
                        HotkeyField::PauseResume => state.settings.hotkey_pause_resume = key_str,
                        HotkeyField::Quit => state.settings.hotkey_quit = key_str,
                    }
                    self.capturing_hotkey = None;
                }
            }
        });
    }

    // Add visual feedback and conflict detection
    egui::Grid::new("hotkey_settings")
        .num_columns(3)
        .spacing([12.0, 10.0])
        .show(ui, |ui| {
            // Mouse navigate hotkey
            ui.label("Mouse Navigate:");
            let is_capturing = self.capturing_hotkey == Some(HotkeyField::MouseNavigate);
            let is_selected = self.hotkey_selected == Some(HotkeyField::MouseNavigate);
            let current_key = &state.settings.hotkey_mouse_navigate;
            let btn_text = if is_capturing { "🎯 Press a key..." } else { current_key };
            let btn_color = if is_capturing { Color32::from_rgb(0, 180, 255) } else if is_selected { Color32::from_rgb(0, 120, 212) } else { Color32::from_rgb(48, 48, 60) };
            let response = ui.add(
                egui::Button::new(btn_text)
                    .desired_width(120.0)
                    .fill(btn_color)
            );
            if response.clicked() {
                self.hotkey_selected = Some(HotkeyField::MouseNavigate);
                self.capturing_hotkey = Some(HotkeyField::MouseNavigate);
            }
            // Visual feedback for key capture
            if is_capturing {
                ui.label(
                    egui::RichText::new("Press any key to assign")
                        .size(11.0)
                        .color(Color32::from_rgb(0, 200, 150))
                        .strong(),
                );
            }
            // Check for conflicts
            if !is_capturing && !current_key.is_empty() {
                let conflicts = [
                    &state.settings.hotkey_pause_resume,
                    &state.settings.hotkey_quit,
                ];
                if conflicts.contains(&current_key) {
                    ui.label(
                        egui::RichText::new("⚠️ Duplicate binding")
                            .size(10.0)
                            .color(Color32::from_rgb(255, 100, 100)),
                    );
                }
            }
            ui.end_row();

            // Pause/resume hotkey
            ui.label("Pause/Resume:");
            let is_capturing = self.capturing_hotkey == Some(HotkeyField::PauseResume);
            let is_selected = self.hotkey_selected == Some(HotkeyField::PauseResume);
            let current_key = &state.settings.hotkey_pause_resume;
            let btn_text = if is_capturing { "🎯 Press a key..." } else { current_key };
            let btn_color = if is_capturing { Color32::from_rgb(0, 180, 255) } else if is_selected { Color32::from_rgb(0, 120, 212) } else { Color32::from_rgb(48, 48, 60) };
            let response = ui.add(
                egui::Button::new(btn_text)
                    .desired_width(120.0)
                    .fill(btn_color)
            );
            if response.clicked() {
                self.hotkey_selected = Some(HotkeyField::PauseResume);
                self.capturing_hotkey = Some(HotkeyField::PauseResume);
            }
            if !is_capturing && !current_key.is_empty() {
                let conflicts = [
                    &state.settings.hotkey_mouse_navigate,
                    &state.settings.hotkey_quit,
                ];
                if conflicts.contains(&current_key) {
                    ui.label(
                        egui::RichText::new("⚠️ Duplicate binding")
                            .size(10.0)
                            .color(Color32::from_rgb(255, 100, 100)),
                    );
                }
            }
            ui.end_row();

            // Quit hotkey
            ui.label("Quit:");
            let is_capturing = self.capturing_hotkey == Some(HotkeyField::Quit);
            let is_selected = self.hotkey_selected == Some(HotkeyField::Quit);
            let current_key = &state.settings.hotkey_quit;
            let btn_text = if is_capturing { "🎯 Press a key..." } else { current_key };
            let btn_color = if is_capturing { Color32::from_rgb(0, 180, 255) } else if is_selected { Color32::from_rgb(0, 120, 212) } else { Color32::from_rgb(48, 48, 60) };
            let response = ui.add(
                egui::Button::new(btn_text)
                    .desired_width(120.0)
                    .fill(btn_color)
            );
            if response.clicked() {
                self.hotkey_selected = Some(HotkeyField::Quit);
                self.capturing_hotkey = Some(HotkeyField::Quit);
            }
            if !is_capturing && !current_key.is_empty() {
                let conflicts = [
                    &state.settings.hotkey_mouse_navigate,
                    &state.settings.hotkey_pause_resume,
                ];
                if conflicts.contains(&current_key) {
                    ui.label(
                        egui::RichText::new("⚠️ Duplicate binding")
                            .size(10.0)
                            .color(Color32::from_rgb(255, 100, 100)),
                    );
                }
            }
            ui.end_row();
        });

        ui.add_space(8.0);
        if self.capturing_hotkey.is_some() {
            ui.label(
                egui::RichText::new("Press any key to assign (Esc to cancel)")
                    .size(11.0)
                    .color(Color32::from_rgb(0, 200, 150))
                    .strong(),
            );
        } else {
            ui.label(
                egui::RichText::new("Click a button then press a key to assign")
                    .size(10.0)
                    .color(egui::Color32::from_rgb(140, 140, 160)),
            );
        }
    }

impl Default for SettingsScreen {
    fn default() -> Self {
        Self::new()
    }
}
