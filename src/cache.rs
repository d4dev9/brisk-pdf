use crate::engine::RenderedPage;
use std::collections::{HashMap, VecDeque};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CacheKey {
    pub page: usize,
    pub width: u32,
}

pub struct PageCache {
    max_bytes: usize,
    used_bytes: usize,
    entries: HashMap<CacheKey, RenderedPage>,
    order: VecDeque<CacheKey>,
}

impl PageCache {
    pub fn new(max_bytes: usize) -> Self {
        Self {
            max_bytes,
            used_bytes: 0,
            entries: HashMap::new(),
            order: VecDeque::new(),
        }
    }

    pub fn get(&mut self, key: &CacheKey) -> Option<&RenderedPage> {
        if self.entries.contains_key(key) {
            self.touch(key);
            self.entries.get(key)
        } else {
            None
        }
    }

    pub fn insert(&mut self, key: CacheKey, page: RenderedPage) {
        let size = page.rgba.len();
        if let Some(old) = self.entries.remove(&key) {
            self.used_bytes -= old.rgba.len();
            self.order.retain(|k| k != &key);
        }
        while self.used_bytes + size > self.max_bytes {
            let Some(oldest) = self.order.pop_front() else { break };
            if let Some(evicted) = self.entries.remove(&oldest) {
                self.used_bytes -= evicted.rgba.len();
            }
        }
        if size <= self.max_bytes {
            self.used_bytes += size;
            self.order.push_back(key.clone());
            self.entries.insert(key, page);
        }
    }

    pub fn used_bytes(&self) -> usize {
        self.used_bytes
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    fn touch(&mut self, key: &CacheKey) {
        self.order.retain(|k| k != key);
        self.order.push_back(key.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(bytes: usize) -> RenderedPage {
        RenderedPage { width: 1, height: 1, rgba: vec![0; bytes] }
    }

    fn key(p: usize) -> CacheKey {
        CacheKey { page: p, width: 100 }
    }

    #[test]
    fn evicts_least_recently_used_when_full() {
        let mut c = PageCache::new(200);
        c.insert(key(0), page(100));
        c.insert(key(1), page(100));
        assert!(c.get(&key(0)).is_some());
        c.insert(key(2), page(100));
        assert!(c.get(&key(1)).is_none());
        assert!(c.get(&key(0)).is_some());
        assert!(c.used_bytes() <= 200);
    }

    #[test]
    fn never_exceeds_max_bytes() {
        let mut c = PageCache::new(150);
        for p in 0..10 {
            c.insert(key(p), page(100));
            assert!(c.used_bytes() <= 150);
        }
    }

    #[test]
    fn skips_pages_larger_than_limit() {
        let mut c = PageCache::new(50);
        c.insert(key(0), page(100));
        assert!(c.is_empty());
    }
}