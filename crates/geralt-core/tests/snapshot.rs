mod common;

use std::fs;

use common::{config, search_ids};
use geralt_core::{Database, GeraltError, Metric};
use tempfile::TempDir;

/// a database with two collections of different shapes and metrics.
fn sample_database() -> Database {
    let mut db = Database::new();
    db.create_collection("docs", config(2, Metric::Cosine)).unwrap();
    db.create_collection("images", config(3, Metric::Euclidean)).unwrap();

    let docs = db.collection_mut("docs").unwrap();
    docs.upsert(1, vec![1.0, 0.0]).unwrap();
    docs.upsert(2, vec![0.0, 1.0]).unwrap();

    let images = db.collection_mut("images").unwrap();
    images.upsert(10, vec![0.0, 0.0, 0.0]).unwrap();
    images.upsert(20, vec![5.0, 5.0, 5.0]).unwrap();
    db
}

#[test]
fn round_trip_preserves_every_collection() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("db.snapshot");
    let original = sample_database();

    original.save_snapshot(&path).unwrap();
    let restored = Database::load_snapshot(&path).unwrap();

    for (name, collection) in original.collections() {
        let copy = restored.collection(name).unwrap();
        assert_eq!(copy.config(), collection.config(), "{name}");
        assert_eq!(copy.len(), collection.len(), "{name}");
    }
    assert_eq!(restored.collections().count(), 2);
    assert_eq!(search_ids(restored.collection("docs").unwrap(), &[0.0, 1.0], 1), vec![2]);
    assert_eq!(search_ids(restored.collection("images").unwrap(), &[4.0, 4.0, 4.0], 1), vec![20]);
}

#[test]
fn empty_database_round_trips() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("db.snapshot");

    Database::new().save_snapshot(&path).unwrap();
    assert_eq!(Database::load_snapshot(&path).unwrap().collections().count(), 0);
}

#[test]
fn saving_again_replaces_the_old_snapshot() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("db.snapshot");

    let mut db = sample_database();
    db.save_snapshot(&path).unwrap();
    db.drop_collection("images").unwrap();
    db.save_snapshot(&path).unwrap();

    let restored = Database::load_snapshot(&path).unwrap();
    assert!(restored.collection("images").is_err());
    assert!(restored.collection("docs").is_ok());
}

#[test]
fn save_leaves_no_temp_file_behind() {
    let dir = TempDir::new().unwrap();
    sample_database().save_snapshot(&dir.path().join("db.snapshot")).unwrap();

    let files: Vec<_> = fs::read_dir(dir.path()).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(files, vec!["db.snapshot"]);
}

#[test]
fn missing_file_is_an_io_error() {
    let dir = TempDir::new().unwrap();
    let result = Database::load_snapshot(&dir.path().join("nope.snapshot"));
    assert!(matches!(result, Err(GeraltError::Io(_))));
}

#[test]
fn corrupt_file_is_an_error_not_a_panic() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("db.snapshot");
    fs::write(&path, b"definitely not a snapshot").unwrap();

    assert!(Database::load_snapshot(&path).is_err());
}

#[test]
fn unknown_snapshot_version_is_rejected() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("db.snapshot");
    // postcard bytes for { version: 2, collections: [] }: varint 2, then empty vec length 0
    fs::write(&path, [2u8, 0]).unwrap();

    let error = Database::load_snapshot(&path).err().expect("version 2 must be rejected");
    assert!(error.to_string().contains("unsupported snapshot version 2"), "{error}");
}
