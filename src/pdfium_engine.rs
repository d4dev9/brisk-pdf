use crate::engine::{EngineDocument, EngineError, PageSize, PdfEngine, RenderedPage};
use pdfium_render::prelude::*;
use std::path::Path;

pub struct PdfiumEngine {
    pdfium: &'static Pdfium,
}

impl PdfiumEngine {
    pub fn new() -> Result<Self, EngineError> {
        let bindings = Pdfium::bind_to_library(Pdfium::pdfium_platform_library_name_at_path("./"))
            .or_else(|_| Pdfium::bind_to_system_library())
            .map_err(|e| EngineError::Open(format!("no se encontró pdfium: {e:?}")))?;
        let pdfium: &'static Pdfium = Box::leak(Box::new(Pdfium::new(bindings)));
        Ok(Self { pdfium })
    }
}

impl PdfEngine for PdfiumEngine {
    type Doc = PdfiumDocument;

    fn open(&self, path: &Path) -> Result<Self::Doc, EngineError> {
        let document = self
            .pdfium
            .load_pdf_from_file(path, None)
            .map_err(|e| EngineError::Open(format!("{e:?}")))?;
        Ok(PdfiumDocument { document })
    }
}

pub struct PdfiumDocument {
    document: PdfDocument<'static>,
}

impl EngineDocument for PdfiumDocument {
    fn page_count(&self) -> usize {
        self.document.pages().len() as usize
    }

    fn page_size(&self, index: usize) -> Result<PageSize, EngineError> {
        let page = self
            .document
            .pages()
            .get(index as i32)
            .map_err(|e| EngineError::Render(format!("{e:?}")))?;
        Ok(PageSize {
            width: page.width().value,
            height: page.height().value,
        })
    }

    fn render_page(&self, index: usize, target_width: u32) -> Result<RenderedPage, EngineError> {
        let page = self
            .document
            .pages()
            .get(index as i32)
            .map_err(|e| EngineError::Render(format!("{e:?}")))?;

        let config = PdfRenderConfig::new().set_target_width(target_width as i32);
        let bitmap = page
            .render_with_config(&config)
            .map_err(|e| EngineError::Render(format!("{e:?}")))?;

        let rgba = bitmap
            .as_image()
            .map_err(|e| EngineError::Render(format!("{e:?}")))?
            .into_rgba8();

        Ok(RenderedPage {
            width: rgba.width(),
            height: rgba.height(),
            rgba: rgba.into_raw(),
        })
    }
}