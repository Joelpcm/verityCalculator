//! Native desktop entrypoint for the Destiny 2 Salvation's Edge Verity Calculator.
//!
//! Launches an `eframe`/`egui` window with the bundled application icon and
//! hides the Windows console subsystem in release builds.

// Suppress the background terminal window in release `.exe` builds while keeping
// console output available during debug runs and tests.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod solver;

use eframe::egui;

fn main() -> eframe::Result<()> {
    // Decode the embedded PNG icon for the native window titlebar and taskbar.
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/verity_icon.png"))
        .expect("Embedded verity_icon.png must be valid PNG");

    // Default window dimensions are sized so all input buttons and up to 3
    // dissection steps fit on screen at once without needing to scroll.
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([560.0, 780.0])
            .with_min_inner_size([460.0, 560.0])
            .with_icon(icon),
        ..Default::default()
    };

    eframe::run_native(
        "Verity Calculator",
        native_options,
        Box::new(|cc| Ok(Box::new(app::VerityApp::new(cc)))),
    )
}
