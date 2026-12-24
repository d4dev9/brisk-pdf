use crate::engine::{EngineDocument, EngineError, PageSize, PdfEngine, RenderedPage};
use std::path::{Path, PathBuf};

pub struct Document<D: EngineDocument> {
    path: PathBuf,
    inner: D,
}

impl<D: EngineDocument> Document<D> {
    pub fn open<E: PdfEngine<Doc = D>>(engine: &E, path: &Path) -> Result<Self, EngineError> {
        Ok(Self {
            path: path.to_path_buf(),
            inner: engine.open(path)?,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn page_count(&self) -> usize {
        self.inner.page_count()
    }

    pub fn render_page(&self, index: usize, target_width: u32) -> Result<RenderedPage, EngineError> {
        if index >= self.page_count() {
            return Err(EngineError::PageOutOfRange(index));
        }
        self.inner.render_page(index, target_width)
    }

    pub fn page_size(&self, index: usize) -> Result<PageSize, EngineError> {
        if index >= self.page_count() {
            return Err(EngineError::PageOutOfRange(index));
        }
        self.inner.page_size(index)
    }
}