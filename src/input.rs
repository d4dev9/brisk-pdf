use crate::view::ViewState;
use eframe::egui;

const ZOOM_STEP: f32 = 1.10;
const POINTS_PER_NOTCH: f32 = 50.0;

fn wheel_notches(delta_y: f32, lines: bool, accum: &mut f32) -> i32 {
    *accum += if lines { delta_y } else { delta_y / POINTS_PER_NOTCH };
    let whole = accum.trunc();
    *accum -= whole;
    whole as i32
}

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

pub fn handle_zoom(ctx: &egui::Context, view: &mut ViewState) -> bool {
    let before = view.zoom();
    let acc_id = egui::Id::new("brisk_zoom_wheel_accum");
    let mut accum: f32 = ctx.data(|d| d.get_temp(acc_id)).unwrap_or(0.0);

    let notches: i32 = ctx.input(|i| {
        i.events
            .iter()
            .filter_map(|e| match e {
                egui::Event::MouseWheel { unit, delta, modifiers, .. } if modifiers.ctrl => {
                    let lines = !matches!(unit, egui::MouseWheelUnit::Point);
                    Some((delta.y, lines))
                }
                _ => None,
            })
            .map(|(dy, lines)| wheel_notches(dy, lines, &mut accum))
            .sum()
    });
    ctx.data_mut(|d| d.insert_temp(acc_id, accum));

    for _ in 0..notches.abs() {
        if notches > 0 {
            view.set_zoom(view.zoom() * ZOOM_STEP);
        } else {
            view.set_zoom(view.zoom() / ZOOM_STEP);
        }
    }

    ctx.input(|i| {
        if i.key_pressed(egui::Key::Plus) || i.key_pressed(egui::Key::Equals) {
            view.set_zoom(view.zoom() * ZOOM_STEP);
        }
        if i.key_pressed(egui::Key::Minus) {
            view.set_zoom(view.zoom() / ZOOM_STEP);
        }
        if i.key_pressed(egui::Key::Num0) {
            view.set_zoom(1.0);
        }
    });

    view.zoom() != before
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_line_notch_is_one_step() {
        let mut a = 0.0;
        assert_eq!(wheel_notches(1.0, true, &mut a), 1);
        assert_eq!(wheel_notches(-1.0, true, &mut a), -1);
    }

    #[test]
    fn touchpad_points_accumulate() {
        let mut a = 0.0;
        let total: i32 = (0..10).map(|_| wheel_notches(10.0, false, &mut a)).sum();
        assert_eq!(total, 2); // 100 puntos = 2 muescas
    }
}