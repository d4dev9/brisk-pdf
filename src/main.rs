use anyhow::{Context, Result};
use brisk_pdf::app::BriskApp;
use eframe::egui;
use std::path::PathBuf;

fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let path = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .context("uso: brisk <ruta-al-archivo.pdf>")?;

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([900.0, 1100.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Brisk",
        options,
        Box::new(move |_cc| Ok(Box::new(BriskApp::new(path.clone())))),
    )
    .map_err(|e| anyhow::anyhow!("error de ventana: {e}"))
}