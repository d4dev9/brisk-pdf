use crate::engine::PageSize;
use crate::input;
use crate::view::{render_width, scaled_height, PAGE_GAP};
use crate::viewer::Viewer;
use eframe::egui;
use std::path::PathBuf;

pub struct BriskApp {
    path: PathBuf,
    viewer: Viewer,
    scroll_to: Option<usize>,
}

impl BriskApp {
    pub fn new(path: PathBuf) -> Self {
        let viewer = Viewer::open(&path);
        Self { path, viewer, scroll_to: None }
    }
}

impl eframe::App for BriskApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        if let Some(view) = &mut self.viewer.view {
            let before = view.current_page();
            input::handle_navigation(&ctx, view);
            if view.current_page() != before {
                self.scroll_to = Some(view.current_page());
            }
            input::handle_zoom(&ctx, view);
        }

        egui::Panel::top("barra").show(ui, |ui| {
            if let Some(view) = &self.viewer.view {
                ui.label(format!(
                    "{} — página {} de {} — zoom {:.0}%",
                    self.path.display(),
                    view.current_page() + 1,
                    view.page_count(),
                    view.zoom() * 100.0
                ));
            }
        });

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                if let Err(err) = &self.viewer.document {
                    ui.colored_label(egui::Color32::LIGHT_RED, err);
                    return;
                }
                self.draw_pages(ui, &ctx);
            });
    }
}

impl BriskApp {
    fn draw_pages(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let zoom = self.viewer.view.as_ref().map(|v| v.zoom()).unwrap_or(1.0);
        let width = render_width(ui.available_width(), zoom);
        let sizes: Vec<PageSize> = self.viewer.page_sizes().to_vec();
        let scroll_to = self.scroll_to.take();

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let clip = ui.clip_rect();

                for (index, size) in sizes.iter().enumerate() {
                    let h = scaled_height(size.width, size.height, width);
                    let w = width as f32;
                    let (rect, _) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), h),
                        egui::Sense::hover(),
                    );

                    if Some(index) == scroll_to {
                        ui.scroll_to_rect(rect, Some(egui::Align::TOP));
                    }

                    if rect.intersects(clip) {
                        if let Some(tex) = self.viewer.page_texture(ctx, index, width) {
                            let x = rect.center().x - w / 2.0;
                            let img_rect = egui::Rect::from_min_size(
                                egui::pos2(x, rect.top()),
                                egui::vec2(w, h),
                            );
                            ui.painter().image(
                                tex.id(),
                                img_rect,
                                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                                egui::Color32::WHITE,
                            );
                        }
                    }

                    ui.add_space(PAGE_GAP);
                }
            });
    }
}