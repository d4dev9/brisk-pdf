use std::path::Path;

#[derive(Debug, Clone)]
pub struct RenderedPage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageSize {
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, thiserror::Error)]
pub enum EngineError {
    #[error("no se pudo abrir el documento: {0}")]
    Open(String),
    #[error("página {0} fuera de rango")]
    PageOutOfRange(usize),
    #[error("error al renderizar la página: {0}")]
    Render(String),
}

pub trait PdfEngine {
    type Doc: EngineDocument;

    fn open(&self, path: &Path) -> Result<Self::Doc, EngineError>;
}

pub trait EngineDocument {
    fn page_count(&self) -> usize;

    fn page_size(&self, index: usize) -> Result<PageSize, EngineError>;

    fn render_page(&self, index: usize, target_width: u32) -> Result<RenderedPage, EngineError>;
}