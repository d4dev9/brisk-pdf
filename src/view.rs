pub const MIN_ZOOM: f32 = 0.25;
pub const MAX_ZOOM: f32 = 4.0;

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

    pub fn page_count(&self) -> usize {
        self.page_count
    }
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
}