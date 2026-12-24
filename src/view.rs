pub const MIN_ZOOM: f32 = 0.25;
pub const MAX_ZOOM: f32 = 4.0;
pub const WIDTH_STEP: u32 = 100;
pub const PAGE_GAP: f32 = 12.0;

#[derive(Debug, Clone, PartialEq)]
pub struct ViewState {
    page_count: usize,
    current_page: usize,
    zoom: f32,
}

impl ViewState {
    pub fn new(page_count: usize) -> Self {
        Self { page_count, current_page: 0, zoom: 1.0 }
    }

    pub fn page_count(&self) -> usize {
        self.page_count
    }

    pub fn current_page(&self) -> usize {
        self.current_page
    }

    pub fn zoom(&self) -> f32 {
        self.zoom
    }

    pub fn next_page(&mut self) {
        if self.current_page + 1 < self.page_count {
            self.current_page += 1;
        }
    }

    pub fn previous_page(&mut self) {
        self.current_page = self.current_page.saturating_sub(1);
    }

    pub fn go_to_page(&mut self, index: usize) {
        if index < self.page_count {
            self.current_page = index;
        }
    }

    pub fn set_zoom(&mut self, zoom: f32) {
        self.zoom = zoom.clamp(MIN_ZOOM, MAX_ZOOM);
    }

    pub fn zoom_in(&mut self) {
        self.set_zoom(self.zoom * 1.25);
    }

    pub fn zoom_out(&mut self) {
        self.set_zoom(self.zoom / 1.25);
    }
}

pub fn render_width(available_px: f32, zoom: f32) -> u32 {
    let raw = (available_px * zoom).max(0.0) as u32;
    let rounded = ((raw + WIDTH_STEP / 2) / WIDTH_STEP) * WIDTH_STEP;
    rounded.max(WIDTH_STEP)
}

pub fn scaled_height(page_w: f32, page_h: f32, target_width: u32) -> f32 {
    if page_w <= 0.0 {
        return 0.0;
    }
    page_h * (target_width as f32 / page_w)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn navigation_stays_within_bounds() {
        let mut v = ViewState::new(3);
        v.previous_page();
        assert_eq!(v.current_page(), 0);
        v.next_page();
        v.next_page();
        v.next_page();
        assert_eq!(v.current_page(), 2);
    }

    #[test]
    fn zoom_is_clamped() {
        let mut v = ViewState::new(1);
        v.set_zoom(100.0);
        assert_eq!(v.zoom(), MAX_ZOOM);
        v.set_zoom(0.0);
        assert_eq!(v.zoom(), MIN_ZOOM);
    }

    #[test]
    fn render_width_rounds_to_steps() {
        assert_eq!(render_width(830.0, 1.0), 800);
        assert_eq!(render_width(870.0, 1.0), 900);
        assert_eq!(render_width(10.0, 1.0), WIDTH_STEP);
    }

    #[test]
    fn render_width_applies_zoom() {
        assert_eq!(render_width(800.0, 2.0), 1600);
        assert_eq!(render_width(800.0, 0.5), 400);
    }

    #[test]
    fn scaled_height_keeps_aspect_ratio() {
        let h = scaled_height(595.0, 842.0, 595);
        assert!((h - 842.0).abs() < 0.01);
    }
}