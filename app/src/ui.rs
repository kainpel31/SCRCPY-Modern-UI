use crate::settings::{Settings, ScrcpyPath};
use crate::scrcpy_options::{ScrcpyOptions, OptionCategory, OptionItem, OptionType};
use eframe::egui::{self, Ui};
use egui::{Color32, RichText, Ui, Widget};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use std::sync::mpsc;

#[derive(Clone)]
pub struct AppState {
    settings: Settings,
    scrcpy_options: ScrcpyOptions,
    selected_category: usize,
    scrcpy_path_input: String,
    status_message: String,
    status_color: Color32,
    running_process: Option<Arc<Mutex<Option<std::process::Child>>>>,
    show_update_dialog: bool,
    latest_version: Option<String>,
    checking_update: bool,
    update_receiver: Option<mpsc::Receiver<anyhow::Result<Option<String>>>>,
}

impl AppState {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let settings = Settings::load();
        let scrcpy_options = ScrcpyOptions::all();
        
        // Load previous UI state from persistence
        let selected_category = cc.egui_ctx.data_mut(|d| {
            d.get_persisted(egui::Id::new("selected_category")).unwrap_or(0)
        });

        Self {
            settings,
            scrcpy_options,
            selected_category,
            scrcpy_path_input: String::new(),
            status_message: "Ready".to_string(),
            status_color: Color32::GREEN,
            running_process: None,
            show_update_dialog: false,
            latest_version: None,
            checking_update: false,
            update_receiver: None,
        }
    }

    fn set_status(&mut self, message: &str, color: Color32) {
        self.status_message = message.to_string();
        self.status_color = color;
    }

    fn build_scrcpy_command(&self) -> Command {
        let scrcpy_path = self.settings.scrcpy_executable()
            .unwrap_or_else(|| PathBuf::from("scrcpy"));
        
        let mut cmd = Command::new(scrcpy_path);
        
        // Window settings
        if let Some(title) = &self.settings.window.title {
            if !title.is_empty() {
                cmd.arg("--window-title").arg(title);
            }
        }
        if self.settings.window.fullscreen {
            cmd.arg("--fullscreen");
        }
        if self.settings.window.always_on_top {
            cmd.arg("--always-on-top");
        }
        if let Some(x) = self.settings.window.window_x {
            cmd.arg("--window-x").arg(x.to_string());
        }
        if let Some(y) = self.settings.window.window_y {
            cmd.arg("--window-y").arg(y.to_string());
        }
        if let Some(w) = self.settings.window.window_width {
            cmd.arg("--window-width").arg(w.to_string());
        }
        if let Some(h) = self.settings.window.window_height {
            cmd.arg("--window-height").arg(h.to_string());
        }
        if self.settings.window.window_borderless {
            cmd.arg("--window-borderless");
        }
        if self.settings.window.show_touches {
            cmd.arg("--show-touches");
        }
        if self.settings.window.stay_awake {
            cmd.arg("--stay-awake");
        }
        if self.settings.window.power_off_on_close {
            cmd.arg("--power-off-on-close");
        }
        if self.settings.window.rotation_locked {
            cmd.arg("--rotation-locked");
        }

        // Video settings
        if let Some(max_size) = self.settings.video.max_size {
            cmd.arg("--max-size").arg(max_size.to_string());
        }
        if let Some(bit_rate) = self.settings.video.bit_rate {
            cmd.arg("--bit-rate").arg(bit_rate.to_string());
        }
        if let Some(max_fps) = self.settings.video.max_fps {
            cmd.arg("--max-fps").arg(max_fps.to_string());
        }
        if let Some(orientation) = self.settings.video.lock_video_orientation {
            cmd.arg("--lock-video-orientation").arg(orientation.to_string());
        }
        if let Some(crop) = &self.settings.video.crop {
            if !crop.is_empty() {
                cmd.arg("--crop").arg(crop);
            }
        }
        if self.settings.video.no_video_playback {
            cmd.arg("--no-video-playback");
        }
        if self.settings.video.no_video {
            cmd.arg("--no-video");
        }
        if let Some(codec) = &self.settings.video.video_codec {
            if !codec.is_empty() {
                cmd.arg("--video-codec").arg(codec);
            }
        }
        if let Some(encoder) = &self.settings.video.video_encoder {
            if !encoder.is_empty() {
                cmd.arg("--video-encoder").arg(encoder);
            }
        }
        if let Some(display_id) = self.settings.video.display_id {
            cmd.arg("--display-id").arg(display_id.to_string());
        }

        // Audio settings
        if self.settings.audio.no_audio {
            cmd.arg("--no-audio");
        }
        if let Some(codec) = &self.settings.audio.audio_codec {
            if !codec.is_empty() {
                cmd.arg("--audio-codec").arg(codec);
            }
        }
        if let Some(bit_rate) = self.settings.audio.audio_bit_rate {
            cmd.arg("--audio-bit-rate").arg(bit_rate.to_string());
        }
        if let Some(buffer) = self.settings.audio.audio_buffer {
            cmd.arg("--audio-buffer").arg(buffer.to_string());
        }
        if let Some(source) = &self.settings.audio.audio_source {
            if !source.is_empty() {
                cmd.arg("--audio-source").arg(source);
            }
        }
        if let Some(encoder) = &self.settings.audio.audio_encoder {
            if !encoder.is_empty() {
                cmd.arg("--audio-encoder").arg(encoder);
            }
        }

        // Control settings
        if self.settings.control.no_control {
            cmd.arg("--no-control");
        }
        if self.settings.control.display_only {
            cmd.arg("--display-only");
        }
        if self.settings.control.turn_screen_off {
            cmd.arg("--turn-screen-off");
        }
        if let Some(push_target) = &self.settings.control.push_target {
            if !push_target.is_empty() {
                cmd.arg("--push-target").arg(push_target);
            }
        }
        if let Some(render_driver) = &self.settings.control.render_driver {
            if !render_driver.is_empty() {
                cmd.arg("--render-driver").arg(render_driver);
            }
        }
        if let Some(max_time) = self.settings.control.max_time {
            cmd.arg("--max-time").arg(max_time.to_string());
        }

        // Advanced settings
        if let Some(serial) = &self.settings.advanced.serial {
            if !serial.is_empty() {
                cmd.arg("--serial").arg(serial);
            }
        }
        if let Some(tunnel_host) = &self.settings.advanced.tunnel_host {
            if !tunnel_host.is_empty() {
                cmd.arg("--tunnel-host").arg(tunnel_host);
            }
        }
        if let Some(tunnel_port) = self.settings.advanced.tunnel_port {
            cmd.arg("--tunnel-port").arg(tunnel_port.to_string());
        }
        if self.settings.advanced.no_cleanup {
            cmd.arg("--no-cleanup");
        }
        if self.settings.advanced.power_on {
            cmd.arg("--power-on");
        }
        if self.settings.advanced.legacy_paste {
            cmd.arg("--legacy-paste");
        }
        if let Some(shortcut_mod) = &self.settings.advanced.shortcut_mod {
            if !shortcut_mod.is_empty() {
                cmd.arg("--shortcut-mod").arg(shortcut_mod);
            }
        }
        if self.settings.advanced.show_fps {
            cmd.arg("--show-fps");
        }
        if let Some(video_buffer) = self.settings.advanced.video_buffer {
            cmd.arg("--video-buffer").arg(video_buffer.to_string());
        }
        if let Some(orientation) = self.settings.advanced.lock_screen_orientation {
            cmd.arg("--lock-screen-orientation").arg(orientation.to_string());
        }
        if self.settings.advanced.no_mouse_hover {
            cmd.arg("--no-mouse-hover");
        }
        if self.settings.advanced.clipboard_autosync {
            cmd.arg("--clipboard-autosync");
        }
        if self.settings.advanced.uhs {
            cmd.arg("--uhs");
        }
        if self.settings.advanced.select_usb {
            cmd.arg("--select-usb");
        }
        if self.settings.advanced.select_tcpip {
            cmd.arg("--select-tcpip");
        }
        if let Some(tcpip_port) = self.settings.advanced.tcpip_port {
            cmd.arg("--tcpip-port").arg(tcpip_port.to_string());
        }
        if self.settings.advanced.otg {
            cmd.arg("--otg");
        }
        if let Some(print) = &self.settings.advanced.print {
            if !print.is_empty() {
                cmd.arg("--print").arg(print);
            }
        }
        if self.settings.advanced.version {
            cmd.arg("--version");
        }

        cmd
    }

    fn launch_scrcpy(&mut self) {
        let mut cmd = self.build_scrcpy_command();
        cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
        
        match cmd.spawn() {
            Ok(child) => {
                self.running_process = Some(Arc::new(Mutex::new(Some(child))));
                self.set_status("scrcpy launched successfully", Color32::GREEN);
            }
            Err(e) => {
                self.set_status(&format!("Failed to launch scrcpy: {}", e), Color32::RED);
            }
        }
    }

    fn stop_scrcpy(&mut self) {
        if let Some(process) = self.running_process.take() {
            if let Ok(mut guard) = process.lock() {
                if let Some(mut child) = guard.take() {
                    let _ = child.kill();
                }
            }
        }
        self.set_status("scrcpy stopped", Color32::YELLOW);
    }

    fn format_command_preview(&self, cmd: &Command) -> String {
        let program = cmd.get_program().to_string_lossy();
        let args: Vec<String> = cmd.get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();

        // Format as a proper command line
        let mut parts = vec![program.to_string()];
        for arg in args {
            // Quote args that contain spaces
            if arg.contains(' ') {
                parts.push(format!("\"{}\"", arg));
            } else {
                parts.push(arg);
            }
        }
        parts.join(" ")
    }

    fn check_for_updates(&mut self) {
        self.checking_update = true;
        self.set_status("Checking for updates...", Color32::BLUE);

        let current_version = self.settings.scrcpy.version.clone();
        let ctx = self.running_process.clone(); // Just to capture context, we'll use a channel

        // Use a channel to communicate back to the UI thread
        let (tx, rx) = std::sync::mpsc::channel();
        self.update_receiver = Some(rx);

        thread::spawn(move || {
            let rt = tokio::runtime::Runtime::new().unwrap();
            let result = rt.block_on(async {
                crate::settings::check_scrcpy_update(current_version.as_deref()).await
            });
            let _ = tx.send(result);
        });
    }
}

impl eframe::App for AppState {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Check for update results
        if let Some(receiver) = &self.update_receiver {
            if let Ok(result) = receiver.try_recv() {
                self.checking_update = false;
                self.update_receiver = None;
                match result {
                    Ok(Some(version)) => {
                        self.latest_version = Some(version.clone());
                        self.show_update_dialog = true;
                        self.set_status(&format!("Update available: v{}", version), Color32::BLUE);
                    }
                    Ok(None) => {
                        self.set_status("No updates available", Color32::GREEN);
                    }
                    Err(e) => {
                        self.set_status(&format!("Update check failed: {}", e), Color32::RED);
                    }
                }
            } else if self.checking_update {
                ctx.request_repaint(); // Keep checking
            }
        }

        // Save selected category
        ctx.data_mut(|d| {
            d.insert_persisted(egui::Id::new("selected_category"), self.selected_category);
        });

        // Top panel - scrcpy path and controls
        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Aimllama Scrcpy Frontend");
                ui.separator();
                
                // scrcpy path
                ui.label("scrcpy:");
                let path_display = self.settings.scrcpy.path.as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "Not found (will use PATH)".to_string());
                
                ui.text_edit_singleline(&mut self.scrcpy_path_input)
                    .on_hover_text("Enter path to scrcpy.exe");
                
                if ui.button("Browse").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("Executable", &["exe"])
                        .pick_file() {
                        self.settings.scrcpy.path = Some(path.clone());
                        self.scrcpy_path_input = path.display().to_string();
                    }
                }
                
                if ui.button("Auto-detect").clicked() {
                    if let Some(path) = crate::settings::find_scrcpy() {
                        self.settings.scrcpy.path = Some(path.clone());
                        self.scrcpy_path_input = path.display().to_string();
                        self.set_status("scrcpy auto-detected", Color32::GREEN);
                    } else {
                        self.set_status("scrcpy not found in PATH", Color32::RED);
                    }
                }
                
                ui.checkbox(&mut self.settings.scrcpy.auto_update, "Auto-update");
                
                if ui.button("Check Update").clicked() && !self.checking_update {
                    self.check_for_updates();
                }
                
                ui.separator();
                
                // Launch/Stop buttons
                let is_running = self.running_process.is_some();
                if is_running {
                    if ui.button("Stop scrcpy").clicked() {
                        self.stop_scrcpy();
                    }
                } else {
                    if ui.button("Launch scrcpy").clicked() {
                        if let Err(e) = self.settings.save() {
                            self.set_status(&format!("Failed to save settings: {}", e), Color32::RED);
                        } else {
                            self.launch_scrcpy();
                        }
                    }
                }
            });
            
            // Status bar
            ui.horizontal(|ui| {
                ui.colored_label(self.status_color, &self.status_message);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(version) = &self.settings.scrcpy.version {
                        ui.label(format!("scrcpy v{}", version));
                    }
                });
            });
        });

        // Side panel - Categories
        egui::SidePanel::left("categories").show(ctx, |ui| {
            ui.vertical(|ui| {
                ui.heading("Settings");
                ui.separator();
                
                for (idx, category) in self.scrcpy_options.categories.iter().enumerate() {
                    let is_selected = self.selected_category == idx;
                    let response = ui.selectable_label(is_selected, &category.name);
                    if response.clicked() {
                        self.selected_category = idx;
                    }
                    ui.label(RichText::new(&category.description).small().weak());
                    ui.add_space(4.0);
                }
            });
        });

        // Central panel - Options for selected category
        egui::CentralPanel::default().show(ctx, |ui| {
            if let Some(category) = self.scrcpy_options.categories.get(self.selected_category) {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.heading(&category.name);
                    ui.label(&category.description);
                    ui.separator();
                    
                    egui::Grid::new("options_grid")
                        .num_columns(2)
                        .spacing([20.0, 8.0])
                        .striped(true)
                        .show(ui, |ui| {
                            for option in &category.options {
                                ui.label(RichText::new(&option.name).strong());
                                ui.label(RichText::new(&option.description).small().weak());
                                ui.end_row();
                                
                                ui.label(&option.flag);
                                self.render_option_input(ui, option);
                                ui.end_row();
                            }
                        });
                });
            }
        });

        // Bottom panel - Command preview
        egui::TopBottomPanel::bottom("command_preview").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Command Preview:").strong());
                if ui.button("Copy").clicked() {
                    let cmd = self.build_scrcpy_command();
                    let cmd_str = self.format_command_preview(&cmd);
                    ui.output_mut(|o| o.copied_text = cmd_str);
                }
            });

            let cmd = self.build_scrcpy_command();
            let cmd_str = self.format_command_preview(&cmd);
            egui::ScrollArea::horizontal().show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut cmd_str.as_str())
                        .font(egui::TextStyle::Monospace)
                        .desired_width(f32::INFINITY)
                        .interactive(false)
                );
            });
        });

        // Update dialog
        if self.show_update_dialog {
            egui::Window::new("Update Available")
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    if let Some(version) = &self.latest_version {
                        ui.label(format!("scrcpy version {} is available!", version));
                        ui.label("Would you like to download and update?");
                        ui.horizontal(|ui| {
                            if ui.button("Update").clicked() {
                                self.download_and_update(version.clone());
                                self.show_update_dialog = false;
                            }
                            if ui.button("Later").clicked() {
                                self.show_update_dialog = false;
                            }
                        });
                    }
                });
        }
    }

    pub fn render_option_input(&mut self, ui: &mut Ui, option: &OptionItem) {
        match &option.option_type {
            OptionType::Bool => {
                let mut value = self.get_bool_value(option);
                if ui.checkbox(&mut value, "").changed() {
                    self.set_bool_value(option, value);
                }
            }
            OptionType::Int => {
                let mut value = self.get_int_value(option).unwrap_or(0);
                let response = ui.add(egui::DragValue::new(&mut value).speed(1));
                if response.changed() {
                    self.set_int_value(option, Some(value));
                }
                if option.default.is_some() && ui.button("Default").clicked() {
                    self.set_int_value(option, option.default.as_ref().and_then(|s| s.parse().ok()));
                }
            }
            OptionType::Float => {
                let mut value = self.get_float_value(option).unwrap_or(0.0);
                let response = ui.add(egui::DragValue::new(&mut value).speed(0.1));
                if response.changed() {
                    self.set_float_value(option, Some(value));
                }
            }
            OptionType::String => {
                let mut value = self.get_string_value(option).unwrap_or_default();
                let response = ui.text_edit_singleline(&mut value);
                if response.changed() {
                    self.set_string_value(option, if value.is_empty() { None } else { Some(value) });
                }
            }
            OptionType::Enum(values) => {
                let current = self.get_string_value(option).unwrap_or_default();
                egui::ComboBox::from_id_salt(option.flag.clone())
                    .selected_text(current.clone().unwrap_or_else(|| "Select...".to_string()))
                    .show_ui(ui, |ui| {
                        for val in values {
                            ui.selectable_value(
                                &mut *self.get_string_value_mut(option),
                                Some(val.clone()),
                                val,
                            );
                        }
                        // Allow clearing
                        ui.selectable_value(
                            &mut *self.get_string_value_mut(option),
                            None,
                            "(None)",
                        );
                    });
            }
        }
    }

    fn get_bool_value(&self, option: &OptionItem) -> bool {
        match option.category.as_str() {
            "Window" => match option.flag.as_str() {
                "--fullscreen" => self.settings.window.fullscreen,
                "--always-on-top" => self.settings.window.always_on_top,
                "--window-borderless" => self.settings.window.window_borderless,
                "--show-touches" => self.settings.window.show_touches,
                "--stay-awake" => self.settings.window.stay_awake,
                "--power-off-on-close" => self.settings.window.power_off_on_close,
                "--rotation-locked" => self.settings.window.rotation_locked,
                _ => false,
            },
            "Video" => match option.flag.as_str() {
                "--no-video-playback" => self.settings.video.no_video_playback,
                "--no-video" => self.settings.video.no_video,
                _ => false,
            },
            "Audio" => match option.flag.as_str() {
                "--no-audio" => self.settings.audio.no_audio,
                _ => false,
            },
            "Control" => match option.flag.as_str() {
                "--no-control" => self.settings.control.no_control,
                "--display-only" => self.settings.control.display_only,
                "--turn-screen-off" => self.settings.control.turn_screen_off,
                _ => false,
            },
            "Advanced" => match option.flag.as_str() {
                "--no-cleanup" => self.settings.advanced.no_cleanup,
                "--power-on" => self.settings.advanced.power_on,
                "--legacy-paste" => self.settings.advanced.legacy_paste,
                "--show-fps" => self.settings.advanced.show_fps,
                "--no-mouse-hover" => self.settings.advanced.no_mouse_hover,
                "--clipboard-autosync" => self.settings.advanced.clipboard_autosync,
                "--uhs" => self.settings.advanced.uhs,
                "--select-usb" => self.settings.advanced.select_usb,
                "--select-tcpip" => self.settings.advanced.select_tcpip,
                "--otg" => self.settings.advanced.otg,
                "--version" => self.settings.advanced.version,
                _ => false,
            },
            _ => false,
        }
    }

    fn set_bool_value(&mut self, option: &OptionItem, value: bool) {
        match option.category.as_str() {
            "Window" => match option.flag.as_str() {
                "--fullscreen" => self.settings.window.fullscreen = value,
                "--always-on-top" => self.settings.window.always_on_top = value,
                "--window-borderless" => self.settings.window.window_borderless = value,
                "--show-touches" => self.settings.window.show_touches = value,
                "--stay-awake" => self.settings.window.stay_awake = value,
                "--power-off-on-close" => self.settings.window.power_off_on_close = value,
                "--rotation-locked" => self.settings.window.rotation_locked = value,
                _ => {},
            },
            "Video" => match option.flag.as_str() {
                "--no-video-playback" => self.settings.video.no_video_playback = value,
                "--no-video" => self.settings.video.no_video = value,
                _ => {},
            },
            "Audio" => match option.flag.as_str() {
                "--no-audio" => self.settings.audio.no_audio = value,
                _ => {},
            },
            "Control" => match option.flag.as_str() {
                "--no-control" => self.settings.control.no_control = value,
                "--display-only" => self.settings.control.display_only = value,
                "--turn-screen-off" => self.settings.control.turn_screen_off = value,
                _ => {},
            },
            "Advanced" => match option.flag.as_str() {
                "--no-cleanup" => self.settings.advanced.no_cleanup = value,
                "--power-on" => self.settings.advanced.power_on = value,
                "--legacy-paste" => self.settings.advanced.legacy_paste = value,
                "--show-fps" => self.settings.advanced.show_fps = value,
                "--no-mouse-hover" => self.settings.advanced.no_mouse_hover = value,
                "--clipboard-autosync" => self.settings.advanced.clipboard_autosync = value,
                "--uhs" => self.settings.advanced.uhs = value,
                "--select-usb" => self.settings.advanced.select_usb = value,
                "--select-tcpip" => self.settings.advanced.select_tcpip = value,
                "--otg" => self.settings.advanced.otg = value,
                "--version" => self.settings.advanced.version = value,
                _ => {},
            },
            _ => {},
        }
    }

    fn get_int_value(&self, option: &OptionItem) -> Option<u32> {
        match option.category.as_str() {
            "Window" => match option.flag.as_str() {
                "--window-x" => self.settings.window.window_x.map(|v| v as u32),
                "--window-y" => self.settings.window.window_y.map(|v| v as u32),
                "--window-width" => self.settings.window.window_width,
                "--window-height" => self.settings.window.window_height,
                _ => None,
            },
            "Video" => match option.flag.as_str() {
                "--max-size" => self.settings.video.max_size,
                "--bit-rate" => self.settings.video.bit_rate,
                "--max-fps" => self.settings.video.max_fps,
                "--lock-video-orientation" => self.settings.video.lock_video_orientation,
                "--display-id" => self.settings.video.display_id,
                _ => None,
            },
            "Audio" => match option.flag.as_str() {
                "--audio-bit-rate" => self.settings.audio.audio_bit_rate,
                "--audio-buffer" => self.settings.audio.audio_buffer,
                _ => None,
            },
            "Control" => match option.flag.as_str() {
                "--max-time" => self.settings.control.max_time,
                _ => None,
            },
            "Advanced" => match option.flag.as_str() {
                "--tunnel-port" => self.settings.advanced.tunnel_port.map(|v| v as u32),
                "--video-buffer" => self.settings.advanced.video_buffer,
                "--lock-screen-orientation" => self.settings.advanced.lock_screen_orientation,
                "--tcpip-port" => self.settings.advanced.tcpip_port.map(|v| v as u32),
                _ => None,
            },
            _ => None,
        }
    }

    fn set_int_value(&mut self, option: &OptionItem, value: Option<u32>) {
        match option.category.as_str() {
            "Window" => match option.flag.as_str() {
                "--window-x" => self.settings.window.window_x = value.map(|v| v as i32),
                "--window-y" => self.settings.window.window_y = value.map(|v| v as i32),
                "--window-width" => self.settings.window.window_width = value,
                "--window-height" => self.settings.window.window_height = value,
                _ => {},
            },
            "Video" => match option.flag.as_str() {
                "--max-size" => self.settings.video.max_size = value,
                "--bit-rate" => self.settings.video.bit_rate = value,
                "--max-fps" => self.settings.video.max_fps = value,
                "--lock-video-orientation" => self.settings.video.lock_video_orientation = value,
                "--display-id" => self.settings.video.display_id = value,
                _ => {},
            },
            "Audio" => match option.flag.as_str() {
                "--audio-bit-rate" => self.settings.audio.audio_bit_rate = value,
                "--audio-buffer" => self.settings.audio.audio_buffer = value,
                _ => {},
            },
            "Control" => match option.flag.as_str() {
                "--max-time" => self.settings.control.max_time = value,
                _ => {},
            },
            "Advanced" => match option.flag.as_str() {
                "--tunnel-port" => self.settings.advanced.tunnel_port = value.map(|v| v as u16),
                "--video-buffer" => self.settings.advanced.video_buffer = value,
                "--lock-screen-orientation" => self.settings.advanced.lock_screen_orientation = value,
                "--tcpip-port" => self.settings.advanced.tcpip_port = value.map(|v| v as u16),
                _ => {},
            },
            _ => {},
        }
    }

    fn get_float_value(&self, _option: &OptionItem) -> Option<f32> {
        None
    }

    fn set_float_value(&mut self, _option: &OptionItem, _value: Option<f32>) {}

    fn get_string_value(&self, option: &OptionItem) -> Option<String> {
        match option.category.as_str() {
            "Window" => match option.flag.as_str() {
                "--window-title" => self.settings.window.title.clone(),
                _ => None,
            },
            "Video" => match option.flag.as_str() {
                "--crop" => self.settings.video.crop.clone(),
                "--video-codec" => self.settings.video.video_codec.clone(),
                "--video-encoder" => self.settings.video.video_encoder.clone(),
                _ => None,
            },
            "Audio" => match option.flag.as_str() {
                "--audio-codec" => self.settings.audio.audio_codec.clone(),
                "--audio-source" => self.settings.audio.audio_source.clone(),
                "--audio-encoder" => self.settings.audio.audio_encoder.clone(),
                _ => None,
            },
            "Control" => match option.flag.as_str() {
                "--push-target" => self.settings.control.push_target.clone(),
                "--render-driver" => self.settings.control.render_driver.clone(),
                _ => None,
            },
            "Advanced" => match option.flag.as_str() {
                "--serial" => self.settings.advanced.serial.clone(),
                "--tunnel-host" => self.settings.advanced.tunnel_host.clone(),
                "--shortcut-mod" => self.settings.advanced.shortcut_mod.clone(),
                "--print" => self.settings.advanced.print.clone(),
                _ => None,
            },
            _ => None,
        }
    }

    fn set_string_value(&mut self, option: &OptionItem, value: Option<String>) {
        match option.category.as_str() {
            "Window" => match option.flag.as_str() {
                "--window-title" => self.settings.window.title = value,
                _ => {},
            },
            "Video" => match option.flag.as_str() {
                "--crop" => self.settings.video.crop = value,
                "--video-codec" => self.settings.video.video_codec = value,
                "--video-encoder" => self.settings.video.video_encoder = value,
                _ => {},
            },
            "Audio" => match option.flag.as_str() {
                "--audio-codec" => self.settings.audio.audio_codec = value,
                "--audio-source" => self.settings.audio.audio_source = value,
                "--audio-encoder" => self.settings.audio.audio_encoder = value,
                _ => {},
            },
            "Control" => match option.flag.as_str() {
                "--push-target" => self.settings.control.push_target = value,
                "--render-driver" => self.settings.control.render_driver = value,
                _ => {},
            },
            "Advanced" => match option.flag.as_str() {
                "--serial" => self.settings.advanced.serial = value,
                "--tunnel-host" => self.settings.advanced.tunnel_host = value,
                "--shortcut-mod" => self.settings.advanced.shortcut_mod = value,
                "--print" => self.settings.advanced.print = value,
                _ => {},
            },
            _ => {},
        }
    }

    fn get_string_value_mut(&mut self, option: &OptionItem) -> &mut Option<String> {
        match option.category.as_str() {
            "Window" => match option.flag.as_str() {
                "--window-title" => &mut self.settings.window.title,
                _ => &mut None,
            },
            "Video" => match option.flag.as_str() {
                "--crop" => &mut self.settings.video.crop,
                "--video-codec" => &mut self.settings.video.video_codec,
                "--video-encoder" => &mut self.settings.video.video_encoder,
                _ => &mut None,
            },
            "Audio" => match option.flag.as_str() {
                "--audio-codec" => &mut self.settings.audio.audio_codec,
                "--audio-source" => &mut self.settings.audio.audio_source,
                "--audio-encoder" => &mut self.settings.audio.audio_encoder,
                _ => &mut None,
            },
            "Control" => match option.flag.as_str() {
                "--push-target" => &mut self.settings.control.push_target,
                "--render-driver" => &mut self.settings.control.render_driver,
                _ => &mut None,
            },
            "Advanced" => match option.flag.as_str() {
                "--serial" => &mut self.settings.advanced.serial,
                "--tunnel-host" => &mut self.settings.advanced.tunnel_host,
                "--shortcut-mod" => &mut self.settings.advanced.shortcut_mod,
                "--print" => &mut self.settings.advanced.print,
                _ => &mut None,
            },
            _ => &mut None,
        }
    }

    fn download_and_update(&mut self, version: String) {
        self.set_status(&format!("Downloading scrcpy v{}...", version), Color32::BLUE);

        let version_clone = version.clone();
        let settings_clone = self.settings.clone();
        let ctx = self.running_process.clone(); // Just for capturing, not used

        thread::spawn(move || {
            let rt = tokio::runtime::Runtime::new().unwrap();
            let result = rt.block_on(async {
                crate::settings::download_scrcpy(&version_clone).await
            });

            // In a real app, we'd send this back via a channel to update UI
            match result {
                Ok(path) => {
                    println!("Downloaded scrcpy to: {:?}", path);
                    // Note: In a full implementation, we'd copy to a permanent location
                    // and update settings.scrcpy.path
                }
                Err(e) => {
                    eprintln!("Download failed: {}", e);
                }
            }
        });

        self.settings.scrcpy.version = Some(version);
        let _ = self.settings.save();
        self.show_update_dialog = false;
    }
}