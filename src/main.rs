use eframe::egui;
use std::path::PathBuf;

mod app;
mod screens;
mod types;

use app::AimllamaApp;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    
    // Check for --screenshot flag
    let screenshot_path = args.iter().position(|arg| arg == "--screenshot")
        .and_then(|i| args.get(i + 1))
        .map(PathBuf::from);
    
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 760.0])
            .with_min_inner_size([1024.0, 600.0])
            .with_title("Aimllama")
            .with_active(!screenshot_path.is_some()),
        renderer: eframe::Renderer::Wgpu,
        event_loop_builder: Some(Box::new(|builder| {
            #[cfg(target_os = "windows")]
            {
                use eframe::egui::winit::platform::windows::EventLoopBuilderExtWindows;
                if std::env::args().any(|arg| arg == "--screenshot") {
                    builder.with_window_level(eframe::egui::winit::window::WindowLevel::AlwaysOnBottom);
                }
            }
        })),
        ..Default::default()
    };
    
    eframe::run_native(
        "Aimllama",
        options,
        Box::new(|cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            Box::new(AimllamaApp::new(cc, screenshot_path))
        }),
    )?;
    
    Ok(())
}