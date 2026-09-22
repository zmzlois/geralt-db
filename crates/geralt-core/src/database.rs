use std::collections::HashMap;
use std::path::Path;

use crate::{Collection, CollectionConfig, GeraltError, Result, storage};

/// the top-level handle: a set of named collections.
///
/// not thread-safe on its own on purpose. the server decides how to share it
/// (today an `RwLock`), so the core stays free of any runtime choices.
#[derive(Default)]
pub struct Database {
    collections: HashMap<String, Collection>,
}

impl Database {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn create_collection(&mut self, name: &str, config: CollectionConfig) -> Result<()> {
        if name.trim().is_empty() {
            return Err(GeraltError::InvalidName);
        }
        if self.collections.contains_key(name) {
            return Err(GeraltError::CollectionExists(name.to_owned()));
        }
        self.collections
            .insert(name.to_owned(), Collection::new(config)?);
        Ok(())
    }

    pub fn drop_collection(&mut self, name: &str) -> Result<()> {
        self.collections
            .remove(name)
            .map(|_| ())
            .ok_or_else(|| GeraltError::CollectionNotFound(name.to_owned()))
    }

    pub fn collection(&self, name: &str) -> Result<&Collection> {
        self.collections
            .get(name)
            .ok_or_else(|| GeraltError::CollectionNotFound(name.to_owned()))
    }

    pub fn collection_mut(&mut self, name: &str) -> Result<&mut Collection> {
        self.collections
            .get_mut(name)
            .ok_or_else(|| GeraltError::CollectionNotFound(name.to_owned()))
    }

    pub fn collections(&self) -> impl Iterator<Item = (&str, &Collection)> {
        self.collections.iter().map(|(name, c)| (name.as_str(), c))
    }

    pub fn save_snapshot(&self, path: &Path) -> Result<()> {
        storage::save(self, path)
    }

    pub fn load_snapshot(path: &Path) -> Result<Self> {
        storage::load(path)
    }
}
