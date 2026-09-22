//! index implementations. everything goes through [`VectorIndex`] so the
//! collection doesn't care whether search is exact (flat) or approximate (hnsw).

mod flat;
mod hnsw;

pub use flat::FlatIndex;

/// ids are plain u64s, the caller decides what they mean.
pub type VectorId = u64;

/// one search result: which vector matched and how far it is from the query.
#[derive(Debug, Clone, PartialEq)]
pub struct SearchHit {
    pub id: VectorId,
    pub distance: f32,
}

/// the contract every index must satisfy.
///
/// dimension checks happen in [`crate::Collection`], so implementations can
/// assume every vector they see has the right length.
pub trait VectorIndex: Send + Sync {
    /// insert a vector, replacing any existing one with the same id.
    fn upsert(&mut self, id: VectorId, vector: Vec<f32>);

    /// remove a vector. returns false if it wasn't there.
    fn remove(&mut self, id: VectorId) -> bool;

    /// the `k` closest vectors to `query`, closest first.
    fn search(&self, query: &[f32], k: usize) -> Vec<SearchHit>;

    fn len(&self) -> usize;

    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// every stored vector, used for snapshots so the on-disk format
    /// stays independent of how the index is laid out in memory.
    fn iter(&self) -> Box<dyn Iterator<Item = (VectorId, &[f32])> + '_>;
}
