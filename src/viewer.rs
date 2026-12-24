use crate::cache::{CacheKey, PageCache};
use crate::document::Document;
use crate::engine::RenderedPage;
use crate::pdfium_engine::{PdfiumDocument, PdfiumEngine};
use crate::view::ViewState;
use eframe::egui;
use std::path::Path;

pub const RENDER_WIDTH: u32 = 1000;
pub const CACHE_BYTES: usize = 256 * 1024 * 1024;

pub struct Viewer {
    pub document: Result<Document<PdfiumDocument>, String>,
    pub view: Option<ViewState>,
    cache: PageCache,
    texture: Option<egui::TextureHandle>,
}

impl Viewer {
    pub fn open(path: &Path) -> Self {
        let document = PdfiumEngine::new()
            .map_err(|e| e.to_string())
            .and_then(|engine| Document::open(&engine, path).map_err(|e| e.to_string()));
        let view = document.as_ref().ok().map(|d| ViewState::new(d.page_count()));
        Self {
            document,
            view,
            cache: PageCache::new(CACHE_BYTES),
            texture: None,
        }
    }

    pub fn load_current_page(&mut self, ctx: &egui::Context) {
        let (Some(view), Ok(doc)) = (&self.view, &self.document) else {
            return;
        };
        let index = view.current_page();
        let key = CacheKey { page: index, width: RENDER_WIDTH };

        if self.cache.get(&key).is_none() {
            match doc.render_page(index, RENDER_WIDTH) {
                Ok(page) => self.cache.insert(key.clone(), page),
                Err(e) => {
                    self.document = Err(e.to_string());
                    return;
                }
            }
        }

        if let Some(page) = self.cache.get(&key) {
            self.texture = Some(texture_from(ctx, page));
        }
    }

    pub fn texture(&self) -> Option<&egui::TextureHandle> {
        self.texture.as_ref()
    }
}

fn texture_from(ctx: &egui::Context, page: &RenderedPage) -> egui::TextureHandle {
    let size = [page.width as usize, page.height as usize];
    let image = egui::ColorImage::from_rgba_unmultiplied(size, &page.rgba);
    ctx.load_texture("page", image, egui::TextureOptions::LINEAR)
}