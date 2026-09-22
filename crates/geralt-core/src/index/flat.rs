use std::collections::HashMap;

use super::{SearchHit, VectorId, VectorIndex};
use crate::Metric;

/// brute-force exact search: compare the query against every vector.
///
/// o(n) per query, but always correct, so it's the baseline that
/// approximate indexes (hnsw) get measured against for recall.
pub struct FlatIndex {
    metric: Metric,
    vectors: HashMap<VectorId, Vec<f32>>,
}

impl FlatIndex {
    pub fn new(metric: Metric) -> Self {
        Self {
            metric,
            vectors: HashMap::new(),
        }
    }
}

impl VectorIndex for FlatIndex {
    fn upsert(&mut self, id: VectorId, vector: Vec<f32>) {
        self.vectors.insert(id, vector);
    }

    fn remove(&mut self, id: VectorId) -> bool {
        self.vectors.remove(&id).is_some()
    }

    fn search(&self, query: &[f32], k: usize) -> Vec<SearchHit> {
        let mut hits: Vec<SearchHit> = self
            .vectors
            .iter()
            .map(|(&id, vector)| SearchHit {
                id,
                distance: self.metric.distance(query, vector),
            })
            .collect();
        // total_cmp gives nan a fixed place instead of panicking
        hits.sort_by(|a, b| a.distance.total_cmp(&b.distance));
        hits.truncate(k);
        hits
    }

    fn len(&self) -> usize {
        self.vectors.len()
    }

    fn iter(&self) -> Box<dyn Iterator<Item = (VectorId, &[f32])> + '_> {
        Box::new(self.vectors.iter().map(|(&id, v)| (id, v.as_slice())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_nearest_first() {
        let mut index = FlatIndex::new(Metric::Euclidean);
        index.upsert(1, vec![0.0, 0.0]);
        index.upsert(2, vec![10.0, 10.0]);
        index.upsert(3, vec![1.0, 1.0]);

        let ids: Vec<_> = index
            .search(&[0.5, 0.5], 2)
            .into_iter()
            .map(|h| h.id)
            .collect();
        assert_eq!(ids.len(), 2);
        assert!(!ids.contains(&2));
    }

    #[test]
    fn upsert_replaces_and_remove_deletes() {
        let mut index = FlatIndex::new(Metric::Euclidean);
        index.upsert(1, vec![0.0]);
        index.upsert(1, vec![5.0]);
        assert_eq!(index.len(), 1);
        assert!(index.remove(1));
        assert!(!index.remove(1));
        assert!(index.is_empty());
    }
}
