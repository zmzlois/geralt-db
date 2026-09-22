use serde::{Deserialize, Serialize};

use crate::index::{FlatIndex, SearchHit, VectorId, VectorIndex};
use crate::{GeraltError, Metric, Result};

/// the fixed shape of a collection, chosen at creation time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollectionConfig {
    pub dimension: usize,
    pub metric: Metric,
}

/// a named set of same-dimension vectors plus the index that searches them.
/// this is the layer that enforces "every vector has the right length".
pub struct Collection {
    config: CollectionConfig,
    index: Box<dyn VectorIndex>,
}

impl Collection {
    pub fn new(config: CollectionConfig) -> Result<Self> {
        if config.dimension == 0 {
            return Err(GeraltError::InvalidDimension);
        }
        // flat for now; once hnsw lands this becomes a config choice
        let index = Box::new(FlatIndex::new(config.metric));
        Ok(Self { config, index })
    }

    pub fn config(&self) -> CollectionConfig {
        self.config
    }

    pub fn upsert(&mut self, id: VectorId, vector: Vec<f32>) -> Result<()> {
        self.check_dimension(&vector)?;
        self.index.upsert(id, vector);
        Ok(())
    }

    /// all-or-nothing batch insert: every vector is checked before any is
    /// written, so one bad vector can't leave the batch half applied.
    pub fn upsert_many(&mut self, points: Vec<(VectorId, Vec<f32>)>) -> Result<()> {
        for (_, vector) in &points {
            self.check_dimension(vector)?;
        }
        for (id, vector) in points {
            self.index.upsert(id, vector);
        }
        Ok(())
    }

    pub fn remove(&mut self, id: VectorId) -> bool {
        self.index.remove(id)
    }

    pub fn search(&self, query: &[f32], k: usize) -> Result<Vec<SearchHit>> {
        self.check_dimension(query)?;
        Ok(self.index.search(query, k))
    }

    pub fn len(&self) -> usize {
        self.index.len()
    }

    pub fn is_empty(&self) -> bool {
        self.index.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = (VectorId, &[f32])> + '_ {
        self.index.iter()
    }

    fn check_dimension(&self, vector: &[f32]) -> Result<()> {
        if vector.len() != self.config.dimension {
            return Err(GeraltError::DimensionMismatch {
                expected: self.config.dimension,
                actual: vector.len(),
            });
        }
        Ok(())
    }
}
