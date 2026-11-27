use eframe::egui;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use crate::screens::{DevicesScreen, LayoutsScreen, MirrorScreen, SettingsScreen};
use crate::types::{AppState, ConnectionStatus, GameProfile, KeyMapping, Layout, PhoneInfo, ScreenTab};

pub struct AimllamaApp {
    state: AppState,
    screenshot_path: Option<PathBuf>,
    screenshot_frame_count: u32,
    start_time: Instant,
    devices_screen: DevicesScreen,
    layouts_screen: LayoutsScreen,
    mirror_screen: MirrorScreen,
    settings_screen: SettingsScreen,
}

impl AimllamaApp {
    pub fn new(cc: &eframe::CreationContext<'_>, screenshot_path: Option<PathBuf>) -> Self {
        // Load fonts (using system fonts for now)
        let mut fonts = egui::FontDefinitions::default();
        // Note: Add font files to assets/fonts/ when available
        cc.egui_ctx.set_fonts(fonts);
        
        // Set up style
        let mut style = (*cc.egui_ctx.style()).clone();
        style.visuals.dark_mode = true;
        style.visuals.window_corner_radius = egui::CornerRadius::same(8);
        style.visuals.panel_fill = egui::Color32::from_rgb(18, 18, 22);
        style.visuals.extreme_bg_color = egui::Color32::from_rgb(14, 14, 18);
        style.visuals.faint_bg_color = egui::Color32::from_rgb(22, 22, 28);
        style.visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(28, 28, 36);
        style.visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(36, 36, 46);
        style.visuals.widgets.inactive.weak_bg_fill = egui::Color32::from_rgb(36, 36, 46);
        style.visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(48, 48, 60);
        style.visuals.widgets.active.bg_fill = egui::Color32::from_rgb(56, 56, 70);
        style.visuals.selection.bg_fill = egui::Color32::from_rgb(0, 120, 212);
        style.visuals.hyperlink_color = egui::Color32::from_rgb(0, 160, 255);
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.window_margin = egui::Margin::same(12);
        style.spacing.button_padding = egui::vec2(12.0, 8.0);
        cc.egui_ctx.set_style(style);
        
        let state = AppState::default();
        
        Self {
            state,
            screenshot_path,
            screenshot_frame_count: 0,
            start_time: Instant::now(),
            devices_screen: DevicesScreen::new(),
            layouts_screen: LayoutsScreen::new(),
            mirror_screen: MirrorScreen::new(),
            settings_screen: SettingsScreen::new(),
        }
    }
}

impl eframe::App for AimllamaApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Handle screenshot mode
        if self.screenshot_path.is_some() {
            self.screenshot_frame_count += 1;
            let remaining = 120 - self.screenshot_frame_count;
            if remaining == 0 {
                if let Some(path) = &self.screenshot_path {
                    let _ = ctx.output_mut(|o| {
                        o.commands.push(egui::OutputCommand::SaveScreenshot(
                            path.clone(),
                            egui::ColorImage::new([1280, 760], egui::Color32::BLACK),
                        ));
                    });
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                return;
            }
            // Show countdown overlay
            ctx.output_mut(|o| {
                o.commands.push(egui::OutputCommand::Custom(egui::CustomOutputCommand {
                    id: "screenshot_countdown".to_string(),
                    data: serde_json::to_string(&egui_extras::custom_output::ScreenshotCountdown {
                        remaining,
                        text: format!("Screenshot in: {}", remaining),
                    }).unwrap(),
                }));
            });
        }

        // Handle key capture/rebinding
        if self.settings_screen.capturing_hotkey.is_some() {
            ctx.input(|i| {
                for event in &i.events {
                    if let egui::Event::Key { key, pressed: true, .. } = event {
                        let key_str = format!("{:?}", key);
                        if let Some(field) = self.settings_screen.as_mut().and_then(|s| s.capturing_hotkey) {
                            match field {
                                HotkeyField::MouseNavigate => self.state.settings.hotkey_mouse_navigate = key_str,
                                HotkeyField::PauseResume => self.state.settings.hotkey_pause_resume = key_str,
                                HotkeyField::Quit => self.state.settings.hotkey_quit = key_str,
                            }
                            if let Some(s) = self.settings_screen.as_mut() {
                                s.capturing_hotkey = None;
                            }
                        }
                    }
                }
            });
        }

        // Handle hotkey selection
        if let Some(settings_screen) = &self.settings_screen {
            if settings_screen.hotkey_selected.is_some() && settings_screen.capturing_hotkey.is_none() {
                ctx.input(|i| {
                    if i.key_released(egui::Key::Escape) {
                        if let Some(s) = self.settings_screen.as_mut() {
                            s.hotkey_selected = None;
                        }
                    }
                });
            }
        }

        // Handle screenshot mode (second instance)
        if self.screenshot_path.is_some() {
            self.screenshot_frame_count += 1;
            if self.screenshot_frame_count >= 120 {
                if let Some(path) = &self.screenshot_path {
                    let _ = ctx.output_mut(|o| {
                        o.commands.push(egui::OutputCommand::SaveScreenshot(
                            path.clone(),
                            egui::ColorImage::new([1280, 760], egui::Color32::BLACK),
                        ));
                    });
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                return;
            }
        }
        
        // Top bar
        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add_space(12.0);
                
                // Logo/Title
                ui.label(egui::RichText::new("⌨ SCRCPY Modern UI")
                    .size(20.0)
                    .strong()
                    .color(egui::Color32::from_rgb(0, 180, 255)));
                
                ui.add_space(24.0);
                
                // Navigation tabs
                let tabs = [
                    (ScreenTab::Devices, "📱 Devices"),
                    (ScreenTab::Layouts, "🎮 Layouts"),
                    (ScreenTab::Mirror, "🪞 Mirror"),
                    (ScreenTab::Settings, "⚙ Settings"),
                ];
                
                for (tab, label) in tabs {
                    let is_selected = self.state.current_tab == tab;
                    let response = ui.selectable_label(is_selected, label);
                    if response.clicked() {
                        self.state.current_tab = tab;
                    }
                    ui.add_space(8.0);
                }
                
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // Connection status indicator
                    let status_text = match self.state.connection_status {
                        ConnectionStatus::Disconnected => "● Disconnected",
                        ConnectionStatus::Connecting => "◐ Connecting...",
                        ConnectionStatus::Connected => "● Connected",
                        ConnectionStatus::Mirroring => "● Mirroring",
                    };
                    let status_color = match self.state.connection_status {
                        ConnectionStatus::Disconnected => egui::Color32::from_rgb(200, 60, 60),
                        ConnectionStatus::Connecting => egui::Color32::from_rgb(255, 180, 0),
                        ConnectionStatus::Connected | ConnectionStatus::Mirroring => egui::Color32::from_rgb(60, 200, 100),
                    };
                    ui.label(egui::RichText::new(status_text).color(status_color).size(13.0));
                    ui.add_space(16.0);
                    
                    // Version
                    ui.label(egui::RichText::new("v1.1.9").color(egui::Color32::from_rgb(120, 120, 140)).size(11.0));
                    ui.add_space(12.0);
                });
            });
            
            ui.separator();
        });
        
        // Main content area
        egui::CentralPanel::default().show(ctx, |ui| {
            match self.state.current_tab {
                ScreenTab::Devices => {
                    self.devices_screen.show(ui, &mut self.state);
                }
                ScreenTab::Layouts => {
                    self.layouts_screen.show(ui, &mut self.state);
                }
                ScreenTab::Mirror => {
                    self.mirror_screen.show(ui, &mut self.state);
                }
                ScreenTab::Settings => {
                    self.settings_screen.show(ui, &mut self.state, ctx);
                }
            }
        });
        
        // Bottom status bar
        egui::TopBottomPanel::bottom("bottom_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add_space(12.0);
                // Removed detailed hotkey display (moved to Settings About section)
                ui.label(egui::RichText::new("[SCRCPY Modern UI] Check Settings for keyboard shortcuts ↗️")
                    .size(11.0)
                    .color(egui::Color32::from_rgb(100, 100, 120)));

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new("SCRCPY Modern UI 1.1.9 — ").size(11.0).color(egui::Color32::from_rgb(100, 100, 120)));
                    ui.add_space(12.0);
                });
            });
        });
        
        // Request repaint for animation/screenshot
        ctx.request_repaint();

        // Handle screenshot countdown display
        if self.screenshot_path.is_some() {
            let remaining = 120 - self.screenshot_frame_count;
            if remaining > 0 && remaining <= 119 {
                ctx.output_mut(|o| {
                    o.commands.push(egui::OutputCommand::Custom(egui::CustomOutputCommand {
                        id: "screenshot_countdown".to_string(),
                        data: serde_json::to_string(&egui_extras::custom_output::ScreenshotCountdown {
                            remaining,
                            text: format!("Screenshot in: {}", remaining),
                        }).unwrap(),
                    }));
                });
            }
        }
    }
    
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if let Some(path) = &self.screenshot_path {
            // Screenshot already handled in update()
        }
    }
}