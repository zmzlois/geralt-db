mod common;

use common::config;
use geralt_core::{Database, GeraltError, Metric};

#[test]
fn created_collection_can_be_fetched() {
    let mut db = Database::new();
    db.create_collection("docs", config(3, Metric::Cosine)).unwrap();

    let collection = db.collection("docs").unwrap();
    assert_eq!(collection.config(), config(3, Metric::Cosine));
    assert!(collection.is_empty());
}

#[test]
fn duplicate_name_is_rejected() {
    let mut db = Database::new();
    db.create_collection("docs", config(3, Metric::Cosine)).unwrap();
    let result = db.create_collection("docs", config(8, Metric::Euclidean));

    assert!(matches!(result, Err(GeraltError::CollectionExists(name)) if name == "docs"));
    // the original survives untouched
    assert_eq!(db.collection("docs").unwrap().config().dimension, 3);
}

#[test]
fn empty_or_blank_name_is_rejected() {
    let mut db = Database::new();
    for name in ["", "   "] {
        let result = db.create_collection(name, config(3, Metric::Cosine));
        assert!(matches!(result, Err(GeraltError::InvalidName)), "name {name:?}");
    }
    assert_eq!(db.collections().count(), 0);
}

#[test]
fn invalid_dimension_does_not_create_collection() {
    let mut db = Database::new();
    assert!(db.create_collection("docs", config(0, Metric::Cosine)).is_err());
    assert!(db.collection("docs").is_err());
}

#[test]
fn missing_collection_is_not_found() {
    let mut db = Database::new();
    assert!(matches!(db.collection("nope"), Err(GeraltError::CollectionNotFound(_))));
    assert!(matches!(db.collection_mut("nope"), Err(GeraltError::CollectionNotFound(_))));
    assert!(matches!(db.drop_collection("nope"), Err(GeraltError::CollectionNotFound(_))));
}

#[test]
fn dropped_name_can_be_reused_fresh() {
    let mut db = Database::new();
    db.create_collection("docs", config(2, Metric::Cosine)).unwrap();
    db.collection_mut("docs").unwrap().upsert(1, vec![1.0, 0.0]).unwrap();

    db.drop_collection("docs").unwrap();
    assert!(db.collection("docs").is_err());

    db.create_collection("docs", config(4, Metric::Euclidean)).unwrap();
    let recreated = db.collection("docs").unwrap();
    assert!(recreated.is_empty());
    assert_eq!(recreated.config().dimension, 4);
}

#[test]
fn collections_are_isolated() {
    let mut db = Database::new();
    db.create_collection("a", config(2, Metric::Euclidean)).unwrap();
    db.create_collection("b", config(3, Metric::Euclidean)).unwrap();
    db.collection_mut("a").unwrap().upsert(1, vec![0.0, 0.0]).unwrap();

    assert_eq!(db.collection("a").unwrap().len(), 1);
    assert!(db.collection("b").unwrap().is_empty());
}
