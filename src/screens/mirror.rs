use crate::types::{AppState, ConnectionStatus, MirrorState, ScreenTab, Settings, VideoResolution, PhoneInfo};
use eframe::egui;
use egui::Color32;
use std::path::PathBuf;
use std::process::Command;
use std::time::Instant;
use chrono;
use image;

pub struct MirrorScreen {
    mirror_active: bool,
    show_controls: bool,
    sensitivity: f32,
    show_key_positions: bool,
    show_touch_indicators: bool,
    is_recording: bool,
    recording_start: Option<Instant>,
    last_screenshot_time: Option<Instant>,
    scrcpy_process: Option<std::process::Child>,
    // Track if scrcpy is running
    is_scrcpy_running: bool,
}

impl MirrorScreen {
    pub fn new() -> Self {
        Self {
            mirror_active: false,
            show_controls: true,
            sensitivity: 1.0,
            show_key_positions: true,
            show_touch_indicators: true,
            is_recording: false,
            recording_start: None,
            last_screenshot_time: None,
            scrcpy_process: None,
        }
    }

    fn take_screenshot(&self, state: &mut AppState) {
        // Trigger scrcpy screenshot via CLI: scrcpy --print-file <path>
        let screenshots_dir = directories::ProjectDirs::from("com", "aimllama", "Aimllama")
            .map(|dirs| dirs.data_dir().join("screenshots"))
            .unwrap_or_else(|| PathBuf::from("screenshots"));
        std::fs::create_dir_all(&screenshots_dir).ok();

        let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S").to_string();
        let filepath = screenshots_dir.join(format!("screenshot_{}.png", timestamp));

        let mut cmd = Command::new("scrcpy");
        cmd.arg("--print-file").arg(&filepath);

        match cmd.spawn() {
            Ok(mut child) => {
                // Show loading indicator while screenshot is captured
                let _ = child.wait();
                println!("Screenshot saved: {}", filepath.display());
                // Show toast notification
                // ctx.output_mut(|o| {
                //     o.commands.push(egui::OutputCommand::Notification {
                //         title: "Screenshot saved".to_string(),
                //         content: filepath.display().to_string(),
                //         ..Default::default()
                //     });
                // });
            }
            Err(e) => {
                eprintln!("Failed to trigger scrcpy screenshot: {}", e);
                // Fallback: use existing frame data if available
                if let Some(frame_data) = &state.mirror_state.frame_data {
                    if let Ok(image) = image::load_from_memory(frame_data) {
                        if image.save(&filepath).is_ok() {
                            println!("Fallback screenshot saved: {}", filepath.display());
                        }
                    }
                }
            }
        }
    }

    fn toggle_recording(&mut self, _state: &mut AppState) {
        self.is_recording = !self.is_recording;
        if self.is_recording {
            self.recording_start = Some(Instant::now());
            // Use scrcpy's built-in recording: scrcpy --record=file.mp4
            println!("Recording started via scrcpy --record");
            // Would start: scrcpy --record=recording_<timestamp>.mp4
        } else {
            self.recording_start = None;
            println!("Recording stopped");
            // Would stop scrcpy process gracefully
        }
    }

    fn restart_stream(&self, state: &mut AppState) {
        state.mirror_state = MirrorState::default();
        state.connection_status = ConnectionStatus::Connecting;
        println!("Stream restart - would restart scrcpy process");
        // Would kill existing scrcpy process and start new one
    }

    fn start_scrcpy(&mut self, state: &mut AppState) {
        // Build scrcpy command based on settings
        let mut cmd = Command::new("scrcpy");

        // Video settings
        cmd.arg("--video-bit-rate").arg(state.settings.video_bitrate.to_string());
        cmd.arg("--max-fps").arg(state.settings.video_fps.to_string());

        // Resolution
        match state.settings.video_resolution {
            VideoResolution::Res720p => { cmd.arg("--max-size").arg("720"); }
            VideoResolution::Res1080p => { cmd.arg("--max-size").arg("1080"); }
            VideoResolution::Res1440p => { cmd.arg("--max-size").arg("1440"); }
            VideoResolution::Res4K => { cmd.arg("--max-size").arg("2160"); }
            VideoResolution::Auto => {}
        }

        if state.settings.low_latency_mode {
            cmd.arg("--low-latency");
        }

        if !state.settings.audio_enabled {
            cmd.arg("--no-audio");
        }

        // Recording if enabled
        if self.is_recording {
            let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S").to_string();
            let recordings_dir = directories::ProjectDirs::from("com", "aimllama", "Aimllama")
                .map(|dirs| dirs.data_dir().join("recordings"))
                .unwrap_or_else(|| PathBuf::from("recordings"));
            std::fs::create_dir_all(&recordings_dir).ok();
            let filepath = recordings_dir.join(format!("recording_{}.mp4", timestamp));
            cmd.arg("--record").arg(filepath);
        }

        println!("Starting scrcpy with args: {:?}", cmd.get_args());

        match cmd.spawn() {
            Ok(child) => {
                self.scrcpy_process = Some(child);
                state.connection_status = ConnectionStatus::Mirroring;
            }
            Err(e) => {
                eprintln!("Failed to start scrcpy: {}", e);
                state.connection_status = ConnectionStatus::Disconnected;
            }
        }
}

    pub fn show(&mut self, ui: &mut egui::Ui, state: &mut AppState) {
        if !self.mirror_active {
            self.show_mirror_start(ui, state);
        } else {
            self.show_mirror_active(ui, state);
        }
    }

    fn show_mirror_start(&mut self, ui: &mut egui::Ui, state: &mut AppState) {
        ui.vertical_centered(|ui| {
            ui.add_space(60.0);
            
            // Mirror icon
            ui.label(egui::RichText::new("🪞").size(80.0));
            ui.add_space(24.0);
            
            ui.label(egui::RichText::new("Mirror Your Phone").size(32.0).strong());
            ui.add_space(8.0);
            ui.label(egui::RichText::new("Cast your phone screen to this PC and control it with keyboard, mouse, or controller")
                .size(16.0)
                .color(Color32::from_rgb(140, 140, 160))
                .multiline()
                .wrap());
            
            ui.add_space(40.0);
            
            // Connection status
            if let Some(phone_index) = state.selected_phone {
                if let Some(phone) = state.phones.get(phone_index) {
                    egui::Frame::none()
                        .fill(Color32::from_rgb(28, 28, 36))
                        .stroke(egui::Stroke::new(1.0, Color32::from_rgb(50, 50, 70)))
                        .corner_radius(12.0)
                        .inner_margin(egui::Margin::symmetric(32.0, 24.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(egui::RichText::new(format!("📱 {}", phone.name)).size(18.0).strong());
                                    ui.label(egui::RichText::new(format!("{} • Android {}", phone.model, phone.android_version))
                                        .size(14.0).color(Color32::from_rgb(140, 140, 160)));
                                    
                                    let conn_text = match phone.connection_type {
                                        ConnectionType::USB => "🔌 USB Connected",
                                        ConnectionType::WiFi => "📶 Wi-Fi Connected",
                                        ConnectionType::Bluetooth => "🔵 Bluetooth Connected",
                                    };
                                    ui.add_space(4.0);
                                    ui.label(egui::RichText::new(conn_text).size(13.0).color(Color32::from_rgb(0, 200, 150)).strong());
                                });
                                
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if phone.is_linked {
                                        if ui.add_sized([180.0, 48.0], egui::Button::new("🪞 Start Mirroring")
                                            .fill(Color32::from_rgb(0, 120, 212))).clicked() {
                                            self.mirror_active = true;
                                            state.connection_status = ConnectionStatus::Mirroring;
                                            state.current_tab = ScreenTab::Mirror;
                                            self.start_scrcpy(state);
                                        }
                                    } else {
                                        ui.add_sized([180.0, 48.0], egui::Button::new("🔗 Link First")
                                            .fill(Color32::from_rgb(80, 80, 100)));
                                    }
                                });
                            });
                        });
                    
                    ui.add_space(24.0);
                }
            } else {
                ui.label(egui::RichText::new("⚠ No device selected")
                    .size(16.0)
                    .color(Color32::from_rgb(255, 180, 0)));
                ui.add_space(8.0);
                ui.label(egui::RichText::new("Go to the Devices tab to connect your phone")
                    .size(14.0)
                    .color(Color32::from_rgb(140, 140, 160)));
            }
            
            ui.add_space(40.0);
            
            // Features
            ui.horizontal(|ui| {
                let features = [
                    ("🎮", "Keyboard & Mouse", "Map any key to touch"),
                    ("🕹️", "Controller Support", "XInput/Gamepad mapping"),
                    ("⚡", "Low Latency", "60fps streaming"),
                    ("🎨", "Custom Layouts", "Per-game key maps"),
                ];
                
                for (icon, title, desc) in features {
                    egui::Frame::none()
                        .fill(Color32::from_rgb(22, 22, 28))
                        .stroke(egui::Stroke::new(1.0, Color32::from_rgb(40, 40, 60)))
                        .corner_radius(10.0)
                        .inner_margin(egui::Margin::symmetric(20.0, 16.0))
                        .show(ui, |ui| {
                            ui.vertical_centered(|ui| {
                                ui.label(egui::RichText::new(icon).size(24.0));
                                ui.add_space(8.0);
                                ui.label(egui::RichText::new(title).size(14.0).strong());
                                ui.label(egui::RichText::new(desc).size(11.0).color(Color32::from_rgb(140, 140, 160)));
                            });
                        });
                    
                    if icon != "🎨" {
                        ui.add_space(16.0);
                    }
                }
            });
        });
    }

    fn show_mirror_active(&mut self, ui: &mut egui::Ui, state: &mut AppState) {
        // Top bar with controls
        ui.horizontal(|ui| {
            ui.add_space(12.0);

            // Status
            ui.label(
                egui::RichText::new("🪞 Mirroring Active")
                    .size(18.0)
                    .strong()
                    .color(Color32::from_rgb(0, 220, 255)),
            );
            ui.add_space(24.0);

            // Stats
            ui.label(
                egui::RichText::new(format!("📊 {:.0} FPS", state.mirror_state.fps))
                    .size(13.0)
                    .color(Color32::from_rgb(140, 140, 160)),
            );
            ui.add_space(16.0);
            ui.label(
                egui::RichText::new(format!("⏱ {}ms", state.mirror_state.latency_ms))
                    .size(13.0)
                    .color(Color32::from_rgb(140, 140, 160)),
            );
            ui.add_space(16.0);
            ui.label(
                egui::RichText::new(format!("📡 {:.1} Mbps", state.mirror_state.bitrate_mbps))
                    .size(13.0)
                    .color(Color32::from_rgb(140, 140, 160)),
            );

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add_sized(
                        [100.0, 32.0],
                        egui::Button::new("⏹ Stop").fill(Color32::from_rgb(200, 60, 60)),
                    )
                    .clicked()
                {
                    // Stop scrcpy process
                    if let Some(mut child) = self.scrcpy_process.take() {
                        let _ = child.kill();
                    }
                    self.mirror_active = false;
                    state.connection_status = ConnectionStatus::Connected;
                }
                ui.add_space(8.0);
                if ui
                    .add_sized([100.0, 32.0], egui::Button::new("📷 Screenshot"))
                    .clicked()
                {
                    self.take_screenshot(state);
                }
                ui.add_space(8.0);
                if ui
                    .add_sized([100.0, 32.0], egui::Button::new("⚙ Settings"))
                    .clicked()
                {
                    self.show_controls = !self.show_controls;
                }
            });
        });

        ui.add_space(8.0);
        ui.separator();
        ui.add_space(8.0);

        // Main mirror area with side controls
        ui.horizontal(|ui| {
            // Mirror view (left side - larger)
            let mirror_rect = ui.available_rect_before_wrap();
            let mirror_width = if self.show_controls {
                mirror_rect.width() * 0.75
            } else {
                mirror_rect.width()
            };
            let mirror_height = mirror_rect.height();

            let (rect, response) = ui.allocate_exact_size(
                egui::vec2(mirror_width, mirror_height),
                egui::Sense::click_and_drag(),
            );

            // Draw mirror frame
            let painter = ui.painter();
            painter.rect_filled(
                rect,
                egui::CornerRadius::same(8.0),
                Color32::from_rgb(0, 0, 0),
            );
            painter.rect_stroke(
                rect,
                egui::CornerRadius::same(8.0),
                egui::Stroke::new(2.0, Color32::from_rgb(0, 120, 212)),
            );

            // Simulated phone screen content
            if state.mirror_state.frame_data.is_none() {
                painter.text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "📱 Waiting for phone stream...\n\nConnect your phone and launch a game",
                    egui::FontId::proportional(18.0),
                    Color32::from_rgb(100, 100, 120),
                );
            }

            // Draw key position overlay
            if self.show_key_positions && state.mirror_state.show_overlay {
                if let Some(game_index) = state.selected_game {
                    if let Some(game) = state.game_profiles.get(game_index) {
                        if let Some(layout) = &game.layouts[game.active_layout] {
                            for mapping in &layout.key_mappings {
                                let pos = rect.min
                                    + mapping.position * rect.size() / egui::vec2(400.0, 700.0);
                                let key_rect = egui::Rect::from_min_size(
                                    pos,
                                    mapping.size * rect.size() / egui::vec2(400.0, 700.0),
                                );

                                painter.rect_filled(
                                    key_rect,
                                    egui::CornerRadius::same(8.0),
                                    Color32::from_rgba_premultiplied(
                                        0,
                                        180,
                                        255,
                                        (mapping.opacity * 255.0) as u8,
                                    ),
                                );

                                painter.rect_stroke(
                                    key_rect,
                                    egui::CornerRadius::same(8.0),
                                    egui::Stroke::new(2.0, Color32::from_rgb(0, 220, 255)),
                                );

                                if !mapping.label.is_empty() {
                                    painter.text(
                                        key_rect.center(),
                                        egui::Align2::CENTER_CENTER,
                                        &mapping.label,
                                        egui::FontId::proportional(11.0),
                                        Color32::WHITE,
                                    );
                                }
                            }
                        }
                    }
                }
            }

            // Touch indicators (simulated)
            if self.show_touch_indicators {
                // Would show active touches here
            }

            // Handle click on mirror to add key position
            if response.clicked() {
                // Could add a new key mapping at click position
            }

            // Side controls panel
            if self.show_controls {
                ui.add_space(16.0);
                let controls_width = mirror_rect.width() * 0.23;
                let (controls_rect, _) = ui.allocate_exact_size(
                    egui::vec2(controls_width, mirror_height),
                    egui::Sense::hover(),
                );

                egui::Frame::none()
                    .fill(Color32::from_rgb(22, 22, 28))
                    .stroke(egui::Stroke::new(1.0, Color32::from_rgb(40, 40, 60)))
                    .corner_radius(10.0)
                    .inner_margin(egui::Margin::symmetric(12.0, 16.0))
                    .show_at(ui, controls_rect, |ui| {
                        ui.set_max_width(controls_width);

                        ui.label(egui::RichText::new("Controls").size(16.0).strong());
                        ui.add_space(8.0);
                        ui.separator();
                        ui.add_space(8.0);

                        // Sensitivity
                        ui.label("Sensitivity");
                        ui.add(egui::Slider::new(&mut self.sensitivity, 0.1..=3.0).text("x"));
                        ui.add_space(12.0);

                        // Toggle options
                        ui.checkbox(&mut self.show_key_positions, "Show Key Positions");
                        ui.checkbox(&mut self.show_touch_indicators, "Show Touch Indicators");
                        ui.add_space(12.0);

                        ui.separator();
                        ui.add_space(8.0);

                        // Active layout info
                        if let Some(game_index) = state.selected_game {
                            if let Some(game) = state.game_profiles.get(game_index) {
                                if let Some(layout) = &game.layouts[game.active_layout] {
                                    ui.label(
                                        egui::RichText::new("Active Layout").size(14.0).strong(),
                                    );
                                    ui.label(egui::RichText::new(&layout.name).size(13.0));
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{} keys",
                                            layout.key_mappings.len()
                                        ))
                                        .size(12.0)
                                        .color(Color32::from_rgb(140, 140, 160)),
                                    );
                                    ui.add_space(12.0);

                                    if ui
                                        .add_sized(
                                            [controls_width - 24.0, 32.0],
                                            egui::Button::new("✏️ Edit Layout"),
                                        )
                                        .clicked()
                                    {
                                        state.current_tab = ScreenTab::Layouts;
                                    }
                                }
                            }
                        }

                        ui.add_space(12.0);
                        ui.separator();
                        ui.add_space(8.0);

                        // Quick actions
                        ui.label(egui::RichText::new("Quick Actions").size(14.0).strong());
                        ui.add_space(8.0);

                        if ui
                            .add_sized(
                                [controls_width - 24.0, 32.0],
                                egui::Button::new("📷 Screenshot"),
                            )
                            .clicked()
                        {
                            self.take_screenshot(state);
                        }
                        if ui
                            .add_sized(
                                [controls_width - 24.0, 32.0],
                                egui::Button::new("🎥 Record"),
                            )
                            .clicked()
                        {
                            self.toggle_recording(state);
                        }
                        if ui
                            .add_sized(
                                [controls_width - 24.0, 32.0],
                                egui::Button::new("🔄 Restart Stream"),
                            )
                            .clicked()
                        {
                            self.restart_stream(state);
                        }
                        if ui
                            .add_sized(
                                [controls_width - 24.0, 32.0],
                                egui::Button::new("📱 Switch Game"),
                            )
                            .clicked()
                        {
                            state.current_tab = ScreenTab::Layouts;
                        }
                    });
            }
        });

        // Bottom hint bar
        ui.add_space(8.0);
        ui.separator();
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.add_space(12.0);
            ui.label(egui::RichText::new("[aimllama] F7 = mouse navigate/aim, F8 = pause/resume mapping, Esc/close the mirror window = quit")
                .size(12.0)
                .color(Color32::from_rgb(100, 100, 120)));
        });
    }
}

impl Default for MirrorScreen {
    fn default() -> Self {
        Self::new()
    }
}
