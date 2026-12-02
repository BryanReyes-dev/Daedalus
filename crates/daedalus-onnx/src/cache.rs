use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex, RwLock};

use crate::{ModelRunner, OnnxError};

/// Thread-safe cache of initialized ONNX [`ModelRunner`] sessions keyed by model identifier or path.
#[derive(Debug, Default)]
pub struct SessionCache {
    entries: RwLock<HashMap<String, Arc<Mutex<ModelRunner>>>>,
}

impl SessionCache {
    /// Creates an empty session cache.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns a cached [`ModelRunner`] for `key`, or loads it from `bytes` on a cache miss.
    pub fn get_or_load_bytes(
        &self,
        key: &str,
        bytes: &[u8],
    ) -> Result<Arc<Mutex<ModelRunner>>, OnnxError> {
        // 1. Fast path: read lock
        if let Ok(guard) = self.entries.read() {
            if let Some(runner) = guard.get(key) {
                return Ok(Arc::clone(runner));
            }
        }

        // 2. Cache miss: build the session outside any lock so other readers aren't blocked
        let built = Arc::new(Mutex::new(ModelRunner::from_bytes(bytes)?));

        // 3. Slow path: write lock + double-check in case another thread inserted first
        let mut guard = self
            .entries
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner());

        let entry = guard
            .entry(key.to_owned())
            .or_insert_with(|| Arc::clone(&built));

        Ok(Arc::clone(entry))
    }

    /// Convenience helper that reads a model file from disk on a cache miss.
    pub fn get_or_load_path(&self, path: impl AsRef<Path>) -> Result<Arc<Mutex<ModelRunner>>, OnnxError> {
        let path = path.as_ref();
        let key = path.to_string_lossy();

        if let Ok(guard) = self.entries.read() {
            if let Some(runner) = guard.get(key.as_ref()) {
                return Ok(Arc::clone(runner));
            }
        }

        let bytes = std::fs::read(path)
            .map_err(|err| OnnxError::Io(err.to_string()))?;

        self.get_or_load_bytes(&key, &bytes)
    }

    /// Removes a cached session by key, returning `true` if an entry was evicted.
    pub fn evict(&self, key: &str) -> bool {
        self.entries
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .remove(key)
            .is_some()
    }

    /// Returns the number of currently cached sessions.
    pub fn len(&self) -> usize {
        self.entries
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .len()
    }

    /// Returns `true` if no sessions are cached.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}