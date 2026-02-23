//! Generic registry system.

use arc_swap::ArcSwap;
use std::collections::HashMap;
use std::sync::Arc;
use thiserror::Error;

/// Registry errors.
#[derive(Debug, Error)]
pub enum RegistryError {
    #[error("Entry not found: {0}")]
    NotFound(String),
    #[error("Duplicate entry: {0}")]
    Duplicate(String),
    #[error("Invalid registry format: {0}")]
    InvalidFormat(String),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

/// Registry key type.
pub type RegistryKey = String;

/// A generic registry for storing named entries.
///
/// Uses Arc for shared immutable access, allowing lock-free reads.
#[derive(Debug)]
pub struct Registry<T> {
    entries: Arc<HashMap<RegistryKey, T>>,
    id_map: Arc<HashMap<u32, RegistryKey>>,
    name: &'static str,
}

impl<T> Clone for Registry<T> {
    fn clone(&self) -> Self {
        Self {
            entries: Arc::clone(&self.entries),
            id_map: Arc::clone(&self.id_map),
            name: self.name,
        }
    }
}

impl<T> Default for Registry<T> {
    fn default() -> Self {
        Self::new("unknown")
    }
}

impl<T> Registry<T> {
    /// Create a new empty registry.
    pub fn new(name: &'static str) -> Self {
        Self {
            entries: Arc::new(HashMap::new()),
            id_map: Arc::new(HashMap::new()),
            name,
        }
    }

    /// Get an entry by key.
    pub fn get(&self, key: &str) -> Option<&T> {
        self.entries.get(key)
    }

    /// Get an entry by key, returning an error if not found.
    pub fn get_or_err(&self, key: &str) -> Result<&T, RegistryError> {
        self.entries
            .get(key)
            .ok_or_else(|| RegistryError::NotFound(key.to_string()))
    }

    /// Get an entry by ID.
    pub fn get_by_id(&self, id: u32) -> Option<&T> {
        self.id_map.get(&id).and_then(|key| self.entries.get(key))
    }

    /// Get an entry by ID, returning an error if not found.
    pub fn get_by_id_or_err(&self, id: u32) -> Result<&T, RegistryError> {
        self.get_by_id(id)
            .ok_or_else(|| RegistryError::NotFound(format!("ID {}", id)))
    }

    /// Check if the registry contains a key.
    pub fn contains(&self, key: &str) -> bool {
        self.entries.contains_key(key)
    }

    /// Get the number of entries.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Check if the registry is empty.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Get all keys.
    pub fn keys(&self) -> impl Iterator<Item = &RegistryKey> {
        self.entries.keys()
    }

    /// Get all entries.
    pub fn iter(&self) -> impl Iterator<Item = (&RegistryKey, &T)> {
        self.entries.iter()
    }

    /// Get the registry name.
    pub fn name(&self) -> &'static str {
        self.name
    }
}

/// Builder for creating registries.
pub struct RegistryBuilder<T> {
    entries: HashMap<RegistryKey, T>,
    id_map: HashMap<u32, RegistryKey>,
    name: &'static str,
}

impl<T> RegistryBuilder<T> {
    pub fn new(name: &'static str) -> Self {
        Self {
            entries: HashMap::new(),
            id_map: HashMap::new(),
            name,
        }
    }

    pub fn insert(mut self, key: RegistryKey, value: T) -> Self {
        self.entries.insert(key.clone(), value);
        self
    }

    pub fn insert_with_id(mut self, id: u32, key: RegistryKey, value: T) -> Self {
        self.id_map.insert(id, key.clone());
        self.entries.insert(key, value);
        self
    }

    pub fn build(self) -> Registry<T> {
        Registry {
            entries: Arc::new(self.entries),
            id_map: Arc::new(self.id_map),
            name: self.name,
        }
    }
}

/// Thread-safe registry wrapper using ArcSwap for lock-free updates.
pub struct AtomicRegistry<T> {
    inner: ArcSwap<Registry<T>>,
}

impl<T> AtomicRegistry<T> {
    pub fn new(registry: Registry<T>) -> Self {
        Self {
            inner: ArcSwap::new(Arc::new(registry)),
        }
    }

    pub fn load(&self) -> Arc<Registry<T>> {
        self.inner.load_full()
    }

    pub fn store(&self, registry: Registry<T>) {
        self.inner.store(Arc::new(registry));
    }

    pub fn get(&self, key: &str) -> Option<Arc<T>>
    where
        T: Clone,
    {
        self.inner.load().get(key).cloned().map(Arc::new)
    }
}

impl<T> Default for AtomicRegistry<T> {
    fn default() -> Self {
        Self::new(Registry::new("default"))
    }
}

impl<T> Clone for AtomicRegistry<T> {
    fn clone(&self) -> Self {
        Self {
            inner: ArcSwap::new(self.inner.load_full()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_registry_basic() {
        let registry = RegistryBuilder::new("test")
            .insert_with_id(0, "minecraft:air".to_string(), "Air")
            .insert_with_id(1, "minecraft:stone".to_string(), "Stone")
            .build();

        assert_eq!(registry.get("minecraft:stone"), Some(&"Stone"));
        assert_eq!(registry.get_by_id(1), Some(&"Stone"));
        assert_eq!(registry.get("minecraft:dirt"), None);
    }

    #[test]
    fn test_atomic_registry() {
        let registry = RegistryBuilder::new("test")
            .insert("key1".to_string(), "value1")
            .build();

        let atomic = AtomicRegistry::new(registry);

        let loaded = atomic.load();
        assert_eq!(loaded.get("key1"), Some(&"value1"));
    }
}
