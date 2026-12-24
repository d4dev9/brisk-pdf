use crate::cache::{CacheKey, PageCache};
use crate::document::Document;
use crate::engine::{PageSize, RenderedPage};
use crate::pdfium_engine::{PdfiumDocument, PdfiumEngine};
use crate::view::ViewState;
use eframe::egui;
use std::collections::HashMap;
use std::path::Path;

pub const CACHE_BYTES: usize = 256 * 1024 * 1024;

pub struct Viewer {
    pub document: Result<Document<PdfiumDocument>, String>,
    pub view: Option<ViewState>,
    sizes: Vec<PageSize>,
    cache: PageCache,
    textures: HashMap<CacheKey, egui::TextureHandle>,
}

impl Viewer {
    pub fn open(path: &Path) -> Self {
        let document = PdfiumEngine::new()
            .map_err(|e| e.to_string())
            .and_then(|engine| Document::open(&engine, path).map_err(|e| e.to_string()));

        let (view, sizes) = match &document {
            Ok(doc) => {
                let sizes = (0..doc.page_count())
                    .filter_map(|i| doc.page_size(i).ok())
                    .collect::<Vec<_>>();
                (Some(ViewState::new(doc.page_count())), sizes)
            }
            Err(_) => (None, Vec::new()),
        };

        Self {
            document,
            view,
            sizes,
            cache: PageCache::new(CACHE_BYTES),
            textures: HashMap::new(),
        }
    }

    pub fn page_sizes(&self) -> &[PageSize] {
        &self.sizes
    }

    pub fn page_texture(
        &mut self,
        ctx: &egui::Context,
        index: usize,
        width: u32,
    ) -> Option<egui::TextureHandle> {
        let key = CacheKey { page: index, width };

        if let Some(tex) = self.textures.get(&key) {
            return Some(tex.clone());
        }

        if self.cache.get(&key).is_none() {
            let rendered = match &self.document {
                Ok(doc) => doc.render_page(index, width).ok()?,
                Err(_) => return None,
            };
            self.cache.insert(key.clone(), rendered);
        }

        let page: &RenderedPage = self.cache.get(&key)?;
        let size = [page.width as usize, page.height as usize];
        let image = egui::ColorImage::from_rgba_unmultiplied(size, &page.rgba);
        let tex = ctx.load_texture(format!("page-{index}-{width}"), image, egui::TextureOptions::LINEAR);
        self.textures.insert(key, tex.clone());
        Some(tex)
    }
}