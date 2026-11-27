use crate::types::*;
use eframe::egui;
use egui::Color32;

pub struct DevicesScreen {
    pairing_code: String,
    is_pairing: bool,
}

impl DevicesScreen {
    pub fn new() -> Self {
        Self {
            pairing_code: String::new(),
            is_pairing: false,
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, state: &mut AppState) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.add_space(16.0);

            // Header
            ui.horizontal(|ui| {
                ui.heading(egui::RichText::new("Devices").size(28.0).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add_sized(
                            [140.0, 36.0],
                            egui::Button::new("🔍 Scan for Devices")
                                .fill(Color32::from_rgb(0, 120, 212)),
                        )
                        .clicked()
                    {
                        self.scan_for_devices(state);
                    }
                });
            });

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(16.0);

            if state.phones.is_empty() {
                self.show_no_devices(ui, state);
            } else {
                self.show_device_list(ui, state);
            }

            ui.add_space(24.0);
            ui.separator();
            ui.add_space(16.0);

            // Pairing section
            self.show_pairing_section(ui, state);
        });
    }

    fn show_pairing_section(&mut self, ui: &mut egui::Ui, state: &mut AppState) {
        ui.label(egui::RichText::new("Pair New Device").size(18.0).strong());
        ui.add_space(12.0);

        // Pairing code
        egui::Frame::none()
            .fill(Color32::from_rgb(28, 28, 36))
            .stroke(egui::Stroke::new(1.0, Color32::from_rgb(50, 50, 70)))
            .corner_radius(12.0)
            .inner_margin(egui::Margin::symmetric(24.0, 20.0))
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("🔢 Pairing Code").size(16.0).strong());
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new("On your phone: Developer options → Wireless debugging\n→ Pair device with pairing code and enter:")
                        .size(12.0).color(Color32::from_rgb(140, 140, 160)));
                    ui.add_space(16.0);

                    if self.is_pairing {
                        ui.label(egui::RichText::new(&self.pairing_code)
                            .size(36.0)
                            .monospace()
                            .strong()
                            .color(Color32::from_rgb(0, 220, 255)));
                        ui.add_space(8.0);
                        ui.label(egui::RichText::new("This code expires in 3 minutes").size(11.0).color(Color32::from_rgb(140, 140, 160)));
                    } else {
                        ui.add_space(40.0);
                        ui.vertical_centered(|ui| {
                            ui.label(egui::RichText::new("No active pairing session").size(14.0).color(Color32::from_rgb(100, 100, 120)));
                        });
                    }

                    ui.add_space(16.0);
                    if ui.add_sized([200.0, 36.0], egui::Button::new(
                        if self.is_pairing { "Stop Pairing" } else { "Start Pairing" }
                    ).fill(if self.is_pairing { Color32::from_rgb(200, 60, 60) } else { Color32::from_rgb(0, 120, 212) })).clicked() {
                        self.is_pairing = !self.is_pairing;
                        if self.is_pairing {
                            self.generate_pairing_code();
                        }
                    }
                });
            });
    }

    fn show_no_devices(&self, ui: &mut egui::Ui, state: &AppState) {
        ui.vertical_centered(|ui| {
            ui.add_space(60.0);
            ui.label(egui::RichText::new("📱").size(64.0));
            ui.add_space(16.0);
            ui.label(
                egui::RichText::new("No devices connected")
                    .size(20.0)
                    .color(Color32::from_rgb(160, 160, 180)),
            );
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new("Connect your phone via USB or Wi-Fi to get started")
                    .size(14.0)
                    .color(Color32::from_rgb(120, 120, 140)),
            );
            ui.add_space(24.0);

            // Connection methods
            ui.horizontal(|ui| {
                ui.add_space(ui.available_width() * 0.2);
                self.show_connection_method(
                    ui,
                    "🔌",
                    "USB Cable",
                    "Connect with a data cable\nEnable USB debugging on your phone",
                    Color32::from_rgb(0, 180, 255),
                );
                ui.add_space(24.0);
                self.show_connection_method(
                    ui,
                    "📶",
                    "Wi-Fi",
                    "Pair once, then connect\nwirelessly (Pro feature)",
                    Color32::from_rgb(0, 200, 150),
                );
                ui.add_space(ui.available_width() * 0.2);
            });
        });
    }

    fn show_connection_method(
        &self,
        ui: &mut egui::Ui,
        icon: &str,
        title: &str,
        desc: &str,
        color: Color32,
    ) {
        egui::Frame::none()
            .fill(Color32::from_rgb(28, 28, 36))
            .stroke(egui::Stroke::new(1.0, Color32::from_rgb(50, 50, 70)))
            .corner_radius(12.0)
            .inner_margin(egui::Margin::symmetric(24.0, 20.0))
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new(icon).size(32.0));
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new(title).size(16.0).strong().color(color));
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(desc)
                            .size(12.0)
                            .color(Color32::from_rgb(140, 140, 160)),
                    );
                });
            });
    }

    fn show_device_list(&mut self, ui: &mut egui::Ui, state: &mut AppState) {
        ui.label(egui::RichText::new("Connected Devices").size(18.0).strong());
        ui.add_space(12.0);

        let phones = state.phones.clone();
        for (index, phone) in phones.iter().enumerate() {
            let is_selected = state.selected_phone == Some(index);

            egui::Frame::none()
                .fill(if is_selected {
                    Color32::from_rgb(0, 120, 212)
                } else {
                    Color32::from_rgb(28, 28, 36)
                })
                .stroke(egui::Stroke::new(
                    1.0,
                    if is_selected {
                        Color32::from_rgb(0, 180, 255)
                    } else {
                        Color32::from_rgb(50, 50, 70)
                    },
                ))
                .corner_radius(10.0)
                .inner_margin(egui::Margin::symmetric(16.0, 14.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        // Device icon
                        let icon_color = if is_selected {
                            Color32::WHITE
                        } else {
                            Color32::from_rgb(0, 180, 255)
                        };
                        ui.label(egui::RichText::new("📱").size(28.0).color(icon_color));
                        ui.add_space(12.0);

                        // Device info
                        ui.vertical(|ui| {
                            let text_color = if is_selected {
                                Color32::WHITE
                            } else {
                                Color32::WHITE
                            };
                            ui.label(
                                egui::RichText::new(&phone.name)
                                    .size(16.0)
                                    .strong()
                                    .color(text_color),
                            );
                            ui.label(
                                egui::RichText::new(format!(
                                    "{} • Android {}",
                                    phone.model, phone.android_version
                                ))
                                .size(12.0)
                                .color(if is_selected {
                                    Color32::from_rgb(200, 220, 255)
                                } else {
                                    Color32::from_rgb(140, 140, 160)
                                }),
                            );

                            // Status badges
                            ui.horizontal(|ui| {
                                let conn_color = match phone.connection_type {
                                    ConnectionType::USB => Color32::from_rgb(0, 200, 150),
                                    ConnectionType::WiFi => Color32::from_rgb(255, 180, 0),
                                    ConnectionType::Bluetooth => Color32::from_rgb(100, 150, 255),
                                };
                                let conn_text = match phone.connection_type {
                                    ConnectionType::USB => "🔌 USB",
                                    ConnectionType::WiFi => "📶 Wi-Fi",
                                    ConnectionType::Bluetooth => "🔵 Bluetooth",
                                };
                                ui.label(
                                    egui::RichText::new(conn_text)
                                        .size(11.0)
                                        .color(conn_color)
                                        .strong(),
                                );

                                if phone.is_linked {
                                    ui.add_space(8.0);
                                    ui.label(
                                        egui::RichText::new("🔗 Linked")
                                            .size(11.0)
                                            .color(Color32::from_rgb(0, 200, 150))
                                            .strong(),
                                    );
                                }

                                if let Some(battery) = phone.battery_level {
                                    ui.add_space(8.0);
                                    let battery_color = if battery > 20 {
                                        Color32::from_rgb(0, 200, 150)
                                    } else {
                                        Color32::from_rgb(255, 100, 100)
                                    };
                                    ui.label(
                                        egui::RichText::new(format!("🔋 {}%", battery))
                                            .size(11.0)
                                            .color(battery_color),
                                    );
                                }
                            });
                        });

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add_sized(
                                    [100.0, 32.0],
                                    egui::Button::new(if is_selected {
                                        "Selected ✓"
                                    } else {
                                        "Select"
                                    }),
                                )
                                .clicked()
                            {
                                state.selected_phone = Some(index);
                            }

                            if phone.is_linked {
                                ui.add_space(8.0);
                                if ui
                                    .add_sized(
                                        [120.0, 32.0],
                                        egui::Button::new("🎮 Launch")
                                            .fill(Color32::from_rgb(0, 160, 100)),
                                    )
                                    .clicked()
                                {
                                    state.connection_status = ConnectionStatus::Mirroring;
                                    state.current_tab = ScreenTab::Mirror;
                                }
                            }
                        });
                    });
                });

            ui.add_space(8.0);
        }
    }

    fn scan_for_devices(&self, state: &mut AppState) {
        // Simulate device discovery
        state.phones.push(PhoneInfo {
            id: "emulator-5554".to_string(),
            name: "Pixel 8 Pro".to_string(),
            model: "Pixel 8 Pro".to_string(),
            android_version: "14".to_string(),
            connection_type: ConnectionType::USB,
            battery_level: Some(87),
            screen_resolution: Some((1344, 2992)),
            is_linked: false,
            last_seen: chrono::Utc::now(),
        });
        state.connection_status = ConnectionStatus::Connecting;
    }

    fn generate_pairing_code(&mut self) {
        // Simple pairing code generation without rand crate
        use std::time::{SystemTime, UNIX_EPOCH};
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        self.pairing_code = format!("{:06}", timestamp % 1_000_000);
    }
}

impl Default for DevicesScreen {
    fn default() -> Self {
        Self::new()
    }
}
