use crate::types::*;
use eframe::egui;
use egui::Color32;

pub mod devices;
pub mod layouts;
pub mod mirror;
pub mod settings;

pub use devices::DevicesScreen;
pub use layouts::LayoutsScreen;
pub use mirror::MirrorScreen;
pub use settings::SettingsScreen;