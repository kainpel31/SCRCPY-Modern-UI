use eframe::egui;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

mod settings;
mod scrcpy_options;
mod ui;

use settings::{Settings, ScrcpyPath};
use scrcpy_options::{ScrcpyOptions, OptionCategory};
use ui::AppState;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1000.0, 700.0])
            .with_min_inner_size([800.0, 600.0])
            .with_title("Aimllama Scrcpy Frontend"),
        ..Default::default()
    };

    eframe::run_native(
        "Aimllama Scrcpy Frontend",
        options,
        Box::new(|cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            let app_state = AppState::new(cc);
            Ok(Box::new(app_state))
        }),
    )
}

fn run_with_screenshot(path: &Path, output: &Path) -> anyhow::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1000.0, 700.0])
            .with_active(false),
        ..Default::default()
    };

    // We'll run the app, draw some frames, then take a screenshot
    // This is a placeholder - the actual implementation would need more work
    eframe::run_native(
        "Aimllama Scrcpy Frontend",
        options,
        Box::new(|cc| {
            let ctx = cc.egui_ctx.clone();
            let output_path = output.to_path_buf();
            
            thread::spawn(move || {
                thread::sleep(Duration::from_millis(500));
                let mut frame_count = 0;
                let max_frames = 120;
                
                loop {
                    ctx.request_repaint();
                    thread::sleep(Duration::from_millis(16));
                    frame_count += 1;
                    if frame_count >= max_frames {
                        break;
                    }
                }
                
                // Save screenshot - this would need the actual window handle
                // For now we just exit
                std::process::exit(0);
            });
            
            Ok(Box::new(AppState::new(cc)))
        }),
    )
}