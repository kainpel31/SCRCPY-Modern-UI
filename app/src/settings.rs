use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;
use dirs;
use which::which;
use std::fs;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub scrcpy: ScrcpyPath,
    pub window: WindowSettings,
    pub video: VideoSettings,
    pub audio: AudioSettings,
    pub control: ControlSettings,
    pub advanced: AdvancedSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScrcpyPath {
    pub path: Option<PathBuf>,
    pub auto_update: bool,
    pub version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowSettings {
    pub title: Option<String>,
    pub fullscreen: bool,
    pub always_on_top: bool,
    pub window_x: Option<i32>,
    pub window_y: Option<i32>,
    pub window_width: Option<u32>,
    pub window_height: Option<u32>,
    pub window_borderless: bool,
    pub show_touches: bool,
    pub stay_awake: bool,
    pub power_off_on_close: bool,
    pub rotation_locked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoSettings {
    pub max_size: Option<u32>,
    pub bit_rate: Option<u32>,
    pub max_fps: Option<u32>,
    pub lock_video_orientation: Option<u32>,
    pub crop: Option<String>,
    pub no_video_playback: bool,
    pub no_video: bool,
    pub video_codec: Option<String>,
    pub video_encoder: Option<String>,
    pub display_id: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioSettings {
    pub no_audio: bool,
    pub audio_codec: Option<String>,
    pub audio_bit_rate: Option<u32>,
    pub audio_buffer: Option<u32>,
    pub audio_source: Option<String>,
    pub audio_encoder: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ControlSettings {
    pub no_control: bool,
    pub display_only: bool,
    pub turn_screen_off: bool,
    pub window_title: Option<String>,
    pub push_target: Option<String>,
    pub render_driver: Option<String>,
    pub max_time: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdvancedSettings {
    pub serial: Option<String>,
    pub tunnel_host: Option<String>,
    pub tunnel_port: Option<u16>,
    pub no_cleanup: bool,
    pub power_on: bool,
    pub show_touches: bool,
    pub legacy_paste: bool,
    pub shortcut_mod: Option<String>,
    pub show_fps: bool,
    pub video_buffer: Option<u32>,
    pub lock_screen_orientation: Option<u32>,
    pub no_mouse_hover: bool,
    pub clipboard_autosync: bool,
    pub uhs: bool,
    pub select_usb: bool,
    pub select_tcpip: bool,
    pub tcpip_port: Option<u16>,
    pub otg: bool,
    pub print: Option<String>,
    pub version: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            scrcpy: ScrcpyPath::default(),
            window: WindowSettings::default(),
            video: VideoSettings::default(),
            audio: AudioSettings::default(),
            control: ControlSettings::default(),
            advanced: AdvancedSettings::default(),
        }
    }
}

impl Default for ScrcpyPath {
    fn default() -> Self {
        Self {
            path: find_scrcpy(),
            auto_update: false,
            version: None,
        }
    }
}

impl Default for WindowSettings {
    fn default() -> Self {
        Self {
            title: None,
            fullscreen: false,
            always_on_top: false,
            window_x: None,
            window_y: None,
            window_width: None,
            window_height: None,
            window_borderless: false,
            show_touches: false,
            stay_awake: false,
            power_off_on_close: false,
            rotation_locked: false,
        }
    }
}

impl Default for VideoSettings {
    fn default() -> Self {
        Self {
            max_size: None,
            bit_rate: None,
            max_fps: None,
            lock_video_orientation: None,
            crop: None,
            no_video_playback: false,
            no_video: false,
            video_codec: None,
            video_encoder: None,
            display_id: None,
        }
    }
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            no_audio: false,
            audio_codec: None,
            audio_bit_rate: None,
            audio_buffer: None,
            audio_source: None,
            audio_encoder: None,
        }
    }
}

impl Default for ControlSettings {
    fn default() -> Self {
        Self {
            no_control: false,
            display_only: false,
            turn_screen_off: false,
            window_title: None,
            push_target: None,
            render_driver: None,
            max_time: None,
        }
    }
}

impl Default for AdvancedSettings {
    fn default() -> Self {
        Self {
            serial: None,
            tunnel_host: None,
            tunnel_port: None,
            no_cleanup: false,
            power_on: false,
            show_touches: false,
            legacy_paste: false,
            shortcut_mod: None,
            show_fps: false,
            video_buffer: None,
            lock_screen_orientation: None,
            no_mouse_hover: false,
            clipboard_autosync: false,
            uhs: false,
            select_usb: false,
            select_tcpip: false,
            tcpip_port: None,
            otg: false,
            print: None,
            version: false,
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        let config_path = Self::config_path();
        if config_path.exists() {
            if let Ok(content) = std::fs::read_to_string(&config_path) {
                if let Ok(settings) = serde_yaml::from_str(&content) {
                    return settings;
                }
            }
        }
        Self::default()
    }

    pub fn save(&self) -> anyhow::Result<()> {
        let config_path = Self::config_path();
        if let Some(parent) = config_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content = serde_yaml::to_string(self)?;
        std::fs::write(config_path, content)?;
        Ok(())
    }

    fn config_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("aimllama-scrcpy")
            .join("settings.yaml")
    }

    pub fn scrcpy_executable(&self) -> Option<PathBuf> {
        self.scrcpy.path.clone().or_else(find_scrcpy)
    }
}

fn find_scrcpy() -> Option<PathBuf> {
    // First check our managed bin directory
    if let Some(config_dir) = dirs::config_dir() {
        let bin_dir = config_dir.join("aimllama-scrcpy").join("bin");
        let latest_path = bin_dir.join("scrcpy.exe");
        if latest_path.exists() {
            return Some(latest_path);
        }
    }
    // Fall back to PATH
    which("scrcpy").ok()
}

pub async fn check_scrcpy_update(current_version: Option<&str>) -> anyhow::Result<Option<String>> {
    let client = reqwest::Client::new();
    let response = client
        .get("https://api.github.com/repos/Genymobile/scrcpy/releases/latest")
        .header("User-Agent", "aimllama-scrcpy")
        .send()
        .await?;

    if response.status().is_success() {
        let json: serde_json::Value = response.json().await?;
        if let Some(tag_name) = json["tag_name"].as_str() {
            let version = tag_name.trim_start_matches('v');
            if let Some(current) = current_version {
                if version != current {
                    return Ok(Some(version.to_string()));
                }
            } else {
                return Ok(Some(version.to_string()));
            }
        }
    }
    Ok(None)
}

pub async fn download_scrcpy(version: &str) -> anyhow::Result<PathBuf> {
    let url = format!(
        "https://github.com/Genymobile/scrcpy/releases/download/v{}/scrcpy-win64-v{}.zip",
        version, version
    );

    let client = reqwest::Client::new();
    let response = client.get(&url).send().await?;
    let bytes = response.bytes().await?;

    let temp_dir = std::env::temp_dir().join("aimllama-scrcpy-update");
    std::fs::create_dir_all(&temp_dir)?;
    let zip_path = temp_dir.join(format!("scrcpy-{}.zip", version));
    std::fs::write(&zip_path, bytes)?;

    // Extract zip
    let output_dir = temp_dir.join(format!("scrcpy-{}", version));
    if output_dir.exists() {
        std::fs::remove_dir_all(&output_dir)?;
    }

    let file = std::fs::File::open(&zip_path)?;
    let mut archive = zip::ZipArchive::new(file)?;
    archive.extract(&output_dir)?;

    // Find scrcpy.exe
    let mut scrcpy_exe_path = None;
    for entry in walkdir::WalkDir::new(&output_dir) {
        let entry = entry?;
        if entry.file_name().to_string_lossy().to_lowercase() == "scrcpy.exe" {
            scrcpy_exe_path = Some(entry.path().to_path_buf());
            break;
        }
    }

    let scrcpy_exe_path = scrcpy_exe_path.ok_or_else(|| anyhow::anyhow!("scrcpy.exe not found in extracted archive"))?;

    // Copy to a permanent location in config dir
    let config_dir = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("aimllama-scrcpy")
        .join("bin");
    std::fs::create_dir_all(&config_dir)?;

    let target_path = config_dir.join(format!("scrcpy-v{}.exe", version));
    std::fs::copy(&scrcpy_exe_path, &target_path)?;

    // Also create/update a "latest" symlink/copy
    let latest_path = config_dir.join("scrcpy.exe");
    std::fs::copy(&scrcpy_exe_path, &latest_path)?;

    Ok(latest_path)
}