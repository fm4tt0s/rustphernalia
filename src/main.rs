//! FIT Device Viewer
//!
//! A GUI application to view device and sensor information from FIT files.
//! FIT (Flexible and Interoperable Data Transfer) is a file format used by
//! Garmin and other fitness device manufacturers.

mod app;
mod device_info;

use app::FitDeviceViewerApp;

fn main() -> eframe::Result<()> {
    // Configure logging (optional, useful for debugging)
    env_logger::init_from_env(env_logger::Env::default().default_filter_or("warn"));

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([900.0, 600.0])
            .with_min_inner_size([600.0, 400.0])
            .with_title("FIT Device Viewer"),
        ..Default::default()
    };

    eframe::run_native(
        "FIT Device Viewer",
        options,
        Box::new(|cc| Ok(Box::new(FitDeviceViewerApp::new(cc)))),
    )
}
