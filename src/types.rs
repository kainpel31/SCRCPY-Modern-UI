use egui::Color32;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScreenTab {
    Devices,
    Layouts,
    Mirror,
    Settings,
}

impl Default for ScreenTab {
    fn default() -> Self {
        ScreenTab::Devices
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConnectionStatus {
    Disconnected,
    Connecting,
    Connected,
    Mirroring,
}

impl Default for ConnectionStatus {
    fn default() -> Self {
        ConnectionStatus::Disconnected
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhoneInfo {
    pub id: String,
    pub name: String,
    pub model: String,
    pub android_version: String,
    pub connection_type: ConnectionType,
    pub battery_level: Option<u8>,
    pub screen_resolution: Option<(u32, u32)>,
    pub is_linked: bool,
    pub last_seen: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConnectionType {
    USB,
    WiFi,
    Bluetooth,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameProfile {
    pub id: Uuid,
    pub name: String,
    pub package_name: String,
    pub icon_path: Option<String>,
    pub layouts: [Option<Layout>; 3],
    pub active_layout: usize,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

impl Default for GameProfile {
    fn default() -> Self {
        Self {
            id: Uuid::new_v4(),
            name: String::new(),
            package_name: String::new(),
            icon_path: None,
            layouts: [None, None, None],
            active_layout: 0,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Layout {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub key_mappings: Vec<KeyMapping>,
    pub sensitivity: f32,
    pub orientation: Orientation,
    pub template: Option<LayoutTemplate>,
    pub is_pro: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

impl Default for Layout {
    fn default() -> Self {
        Self {
            id: Uuid::new_v4(),
            name: String::new(),
            description: String::new(),
            key_mappings: Vec::new(),
            sensitivity: 1.0,
            orientation: Orientation::Portrait,
            template: None,
            is_pro: false,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Orientation {
    Portrait,
    Landscape,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LayoutTemplate {
    OnFoot,
    Driving,
    Flying,
    MOBA,
    FPS,
    BattleRoyale,
    Racing,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyMapping {
    pub id: Uuid,
    pub key_code: String,
    pub key_name: String,
    pub action_type: ActionType,
    pub position: egui::Pos2,
    pub size: egui::Vec2,
    pub opacity: f32,
    pub label: String,
    pub chord_keys: Vec<String>,
    pub is_hold: bool,
    pub repeat_delay: Option<u32>,
    // Added for smooth transitions
    pub transition_start: Option<Instant>,
    pub transition_target: Option<egui::Pos2>,
}

impl Default for KeyMapping {
    fn default() -> Self {
        Self {
            id: Uuid::new_v4(),
            key_code: String::new(),
            key_name: String::new(),
            action_type: ActionType::Tap,
            position: egui::pos2(0.0, 0.0),
            size: egui::vec2(64.0, 64.0),
            opacity: 0.8,
            label: String::new(),
            chord_keys: Vec::new(),
            is_hold: false,
            repeat_delay: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActionType {
    Tap,
    Swipe,
    Hold,
    Drag,
    Pinch,
    Scroll,
    Macro,
    Chord,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppState {
    pub current_tab: ScreenTab,
    pub connection_status: ConnectionStatus,
    pub phones: Vec<PhoneInfo>,
    pub selected_phone: Option<usize>,
    pub game_profiles: Vec<GameProfile>,
    pub selected_game: Option<usize>,
    pub settings: Settings,
    pub mirror_state: MirrorState,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            current_tab: ScreenTab::default(),
            connection_status: ConnectionStatus::default(),
            phones: Vec::new(),
            selected_phone: None,
            game_profiles: Vec::new(),
            selected_game: None,
            settings: Settings::default(),
            mirror_state: MirrorState::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub video_bitrate: u32,
    pub video_fps: u32,
    pub video_resolution: VideoResolution,
    pub audio_enabled: bool,
    pub audio_bitrate: u32,
    pub low_latency_mode: bool,
    pub auto_connect: bool,
    pub show_touch_indicators: bool,
    pub show_key_positions: bool,
    pub theme: Theme,
    pub language: Language,
    pub check_updates: bool,
    pub telemetry: bool,
    // Global hotkey bindings
    pub hotkey_mouse_navigate: String,
    pub hotkey_pause_resume: String,
    pub hotkey_quit: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            video_bitrate: 8_000_000,
            video_fps: 60,
            video_resolution: VideoResolution::Auto,
            audio_enabled: true,
            audio_bitrate: 128_000,
            low_latency_mode: true,
            auto_connect: true,
            show_touch_indicators: true,
            show_key_positions: true,
            theme: Theme::Dark,
            language: Language::English,
            check_updates: true,
            telemetry: false,
            // Global hotkey bindings (default to F7, F8, Esc)
            hotkey_mouse_navigate: "F7".to_string(),
            hotkey_pause_resume: "F8".to_string(),
            hotkey_quit: "Esc".to_string(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VideoResolution {
    Auto,
    Res720p,
    Res1080p,
    Res1440p,
    Res4K,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Theme {
    Dark,
    Light,
    System,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    English,
    Russian,
    Spanish,
    Chinese,
    Japanese,
    Korean,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MirrorState {
    pub is_active: bool,
    pub frame_texture: Option<egui::TextureHandle>,
    pub frame_data: Option<Vec<u8>>,
    pub frame_size: (u32, u32),
    pub fps: f32,
    pub latency_ms: u32,
    pub bitrate_mbps: f32,
    pub show_overlay: bool,
    pub overlay_opacity: f32,
}

impl Default for MirrorState {
    fn default() -> Self {
        Self {
            is_active: false,
            frame_texture: None,
            frame_data: None,
            frame_size: (0, 0),
            fps: 0.0,
            latency_ms: 0,
            bitrate_mbps: 0.0,
            show_overlay: true,
            overlay_opacity: 0.8,
        }
    }
}