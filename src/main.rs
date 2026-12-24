use anyhow::{Context, Result};
use brisk_pdf::cache::{CacheKey, PageCache};
use brisk_pdf::document::Document;
use brisk_pdf::pdfium_engine::{PdfiumDocument, PdfiumEngine};
use brisk_pdf::view::ViewState;
use eframe::egui;
use std::path::PathBuf;

const RENDER_WIDTH: u32 = 1000;
const CACHE_BYTES: usize = 256 * 1024 * 1024;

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

struct BriskApp {
    document: Result<Document<PdfiumDocument>, String>,
    path: PathBuf,
    view: Option<ViewState>,
    cache: PageCache,
    texture: Option<egui::TextureHandle>,
}

impl BriskApp {
    fn new(path: PathBuf) -> Self {
        let document = PdfiumEngine::new()
            .map_err(|e| e.to_string())
            .and_then(|engine| Document::open(&engine, &path).map_err(|e| e.to_string()));
        let view = document.as_ref().ok().map(|d| ViewState::new(d.page_count()));
        Self {
            document,
            path,
            view,
            cache: PageCache::new(CACHE_BYTES),
            texture: None,
        }
    }

    fn load_current_page(&mut self, ctx: &egui::Context) {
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
            let size = [page.width as usize, page.height as usize];
            let image = egui::ColorImage::from_rgba_unmultiplied(size, &page.rgba);
            self.texture = Some(ctx.load_texture("page", image, egui::TextureOptions::LINEAR));
        }
    }
}

impl eframe::App for BriskApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        ui.input(|i| {
            let next = i.key_pressed(egui::Key::ArrowRight) || i.key_pressed(egui::Key::PageDown);
            let prev = i.key_pressed(egui::Key::ArrowLeft) || i.key_pressed(egui::Key::PageUp);
            if let Some(v) = &mut self.view {
                if next {
                    v.next_page();
                }
                if prev {
                    v.previous_page();
                }
            }
        });

        self.load_current_page(&ctx);

        egui::Panel::top("barra").show(ui, |ui| {
            if let Some(view) = &self.view {
                ui.label(format!(
                    "{} — página {} de {}",
                    self.path.display(),
                    view.current_page() + 1,
                    view.page_count()
                ));
            }
        });

        egui::CentralPanel::default().show(ui, |ui| match &self.document {
            Err(err) => {
                ui.colored_label(egui::Color32::LIGHT_RED, err);
            }
            Ok(_) => {
                if let Some(tex) = &self.texture {
                    egui::ScrollArea::both().show(ui, |ui| {
                        ui.image((tex.id(), tex.resolution_vec2()));
                    });
                }
            }
        });
    }
}