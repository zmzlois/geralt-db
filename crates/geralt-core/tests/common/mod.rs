//! helpers shared by the core integration tests.
//! lives in `common/mod.rs` so cargo doesn't treat it as its own test file.

// each test file compiles its own copy of this module and not every file uses
// every helper, so rust would otherwise warn per file
#![allow(dead_code)]

use geralt_core::{Collection, CollectionConfig, Metric};

pub fn config(dimension: usize, metric: Metric) -> CollectionConfig {
    CollectionConfig { dimension, metric }
}

/// a collection with the given (id, vector) points already inserted.
pub fn collection_with(metric: Metric, points: &[(u64, &[f32])]) -> Collection {
    let dimension = points.first().map_or(2, |(_, v)| v.len());
    let mut collection = Collection::new(config(dimension, metric)).unwrap();
    for &(id, vector) in points {
        collection.upsert(id, vector.to_vec()).unwrap();
    }
    collection
}

/// ids of a search, in result order.
pub fn search_ids(collection: &Collection, query: &[f32], k: usize) -> Vec<u64> {
    collection.search(query, k).unwrap().into_iter().map(|hit| hit.id).collect()
}
