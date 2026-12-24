use crate::input;
use crate::viewer::Viewer;
use eframe::egui;
use std::path::PathBuf;

pub struct BriskApp {
    path: PathBuf,
    viewer: Viewer,
}

impl BriskApp {
    pub fn new(path: PathBuf) -> Self {
        let viewer = Viewer::open(&path);
        Self { path, viewer }
    }
}

impl eframe::App for BriskApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        if let Some(view) = &mut self.viewer.view {
            input::handle_navigation(&ctx, view);
        }
        self.viewer.load_current_page(&ctx);

        egui::Panel::top("barra").show(ui, |ui| {
            if let Some(view) = &self.viewer.view {
                ui.label(format!(
                    "{} — página {} de {}",
                    self.path.display(),
                    view.current_page() + 1,
                    view.page_count()
                ));
            }
        });

        egui::CentralPanel::default().show(ui, |ui| match &self.viewer.document {
            Err(err) => {
                ui.colored_label(egui::Color32::LIGHT_RED, err);
            }
            Ok(_) => {
                if let Some(tex) = self.viewer.texture() {
                    egui::ScrollArea::both().show(ui, |ui| {
                        ui.image((tex.id(), tex.resolution_vec2()));
                    });
                }
            }
        });
    }
}