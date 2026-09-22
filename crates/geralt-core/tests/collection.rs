mod common;

use common::{collection_with, config, search_ids};
use geralt_core::{Collection, GeraltError, Metric};

#[test]
fn zero_dimension_is_rejected() {
    let result = Collection::new(config(0, Metric::Cosine));
    assert!(matches!(result, Err(GeraltError::InvalidDimension)));
}

#[test]
fn upsert_with_wrong_dimension_is_rejected() {
    let mut collection = Collection::new(config(3, Metric::Euclidean)).unwrap();
    let result = collection.upsert(1, vec![1.0, 2.0]);
    assert!(matches!(result, Err(GeraltError::DimensionMismatch { expected: 3, actual: 2 })));
    assert!(collection.is_empty());
}

#[test]
fn search_with_wrong_dimension_is_rejected() {
    let collection = collection_with(Metric::Euclidean, &[(1, &[0.0, 0.0])]);
    let result = collection.search(&[0.0, 0.0, 0.0], 1);
    assert!(matches!(result, Err(GeraltError::DimensionMismatch { expected: 2, actual: 3 })));
}

#[test]
fn upsert_many_writes_nothing_when_one_vector_is_bad() {
    let mut collection = Collection::new(config(2, Metric::Euclidean)).unwrap();
    let batch = vec![(1, vec![0.0, 0.0]), (2, vec![1.0]), (3, vec![2.0, 2.0])];

    assert!(collection.upsert_many(batch).is_err());
    assert!(collection.is_empty(), "a failed batch must not be half applied");
}

#[test]
fn upsert_many_with_repeated_id_keeps_last_vector() {
    let mut collection = Collection::new(config(1, Metric::Euclidean)).unwrap();
    collection.upsert_many(vec![(1, vec![0.0]), (1, vec![9.0])]).unwrap();

    assert_eq!(collection.len(), 1);
    let hit = &collection.search(&[9.0], 1).unwrap()[0];
    assert_eq!((hit.id, hit.distance), (1, 0.0));
}

#[test]
fn upsert_replaces_existing_vector() {
    let mut collection = collection_with(Metric::Euclidean, &[(1, &[0.0, 0.0])]);
    collection.upsert(1, vec![5.0, 5.0]).unwrap();

    assert_eq!(collection.len(), 1);
    assert_eq!(collection.search(&[5.0, 5.0], 1).unwrap()[0].distance, 0.0);
}

#[test]
fn remove_reports_whether_the_id_existed() {
    let mut collection = collection_with(Metric::Euclidean, &[(1, &[0.0, 0.0])]);
    assert!(collection.remove(1));
    assert!(!collection.remove(1));
    assert!(!collection.remove(42));
    assert!(collection.is_empty());
}

#[test]
fn search_respects_the_limit() {
    let collection = collection_with(
        Metric::Euclidean,
        &[(1, &[0.0, 0.0]), (2, &[1.0, 0.0]), (3, &[2.0, 0.0])],
    );
    assert_eq!(search_ids(&collection, &[0.0, 0.0], 0), Vec::<u64>::new());
    assert_eq!(search_ids(&collection, &[0.0, 0.0], 2), vec![1, 2]);
    // asking for more than exists just returns everything
    assert_eq!(search_ids(&collection, &[0.0, 0.0], 100), vec![1, 2, 3]);
}

#[test]
fn search_on_empty_collection_returns_nothing() {
    let collection = Collection::new(config(2, Metric::Cosine)).unwrap();
    assert!(collection.search(&[1.0, 0.0], 5).unwrap().is_empty());
}

#[test]
fn results_are_ordered_closest_first() {
    let collection = collection_with(
        Metric::Euclidean,
        &[(1, &[9.0, 9.0]), (2, &[1.0, 1.0]), (3, &[4.0, 4.0]), (4, &[0.0, 0.0])],
    );
    let hits = collection.search(&[0.0, 0.0], 4).unwrap();
    let ids: Vec<_> = hits.iter().map(|h| h.id).collect();

    assert_eq!(ids, vec![4, 2, 3, 1]);
    assert!(hits.windows(2).all(|pair| pair[0].distance <= pair[1].distance));
}

#[test]
fn metric_changes_the_ranking() {
    // `small` points the same way as the query, `big` is off-angle but huge.
    // cosine and euclidean care about direction/position, dot product rewards magnitude.
    let points: &[(u64, &[f32])] = &[(1, &[1.0, 0.0]), (2, &[5.0, 5.0])];
    let query = [1.0, 0.0];

    assert_eq!(search_ids(&collection_with(Metric::Cosine, points), &query, 1), vec![1]);
    assert_eq!(search_ids(&collection_with(Metric::Euclidean, points), &query, 1), vec![1]);
    assert_eq!(search_ids(&collection_with(Metric::DotProduct, points), &query, 1), vec![2]);
}

#[test]
fn cosine_with_zero_vector_is_finite() {
    let collection = collection_with(Metric::Cosine, &[(1, &[0.0, 0.0])]);
    let hit = &collection.search(&[1.0, 0.0], 1).unwrap()[0];
    assert_eq!(hit.distance, 1.0);
}
