pub mod app;
pub mod cache;
pub mod document;
pub mod engine;
pub mod input;
pub mod pdfium_engine;
pub mod view;
pub mod viewer;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_is_set() {
        assert!(!VERSION.is_empty());
    }
}