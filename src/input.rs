use crate::view::ViewState;
use eframe::egui;

pub fn handle_navigation(ctx: &egui::Context, view: &mut ViewState) {
    ctx.input(|i| {
        if i.key_pressed(egui::Key::ArrowRight) || i.key_pressed(egui::Key::PageDown) {
            view.next_page();
        }
        if i.key_pressed(egui::Key::ArrowLeft) || i.key_pressed(egui::Key::PageUp) {
            view.previous_page();
        }
    });
}