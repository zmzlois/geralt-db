//! snapshot persistence: dump every collection to one file, read it back.
//!
//! the snapshot stores raw (id, vector) records, not index internals, so we can
//! swap flat for hnsw later and old snapshots still load (the index just gets
//! rebuilt). encoded with postcard, a compact serde format.

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::{CollectionConfig, Database, Result, VectorId};

/// bump this whenever the snapshot layout changes.
const SNAPSHOT_VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
struct Snapshot {
    version: u32,
    collections: Vec<CollectionSnapshot>,
}

#[derive(Serialize, Deserialize)]
struct CollectionSnapshot {
    name: String,
    config: CollectionConfig,
    records: Vec<(VectorId, Vec<f32>)>,
}

pub(crate) fn save(db: &Database, path: &Path) -> Result<()> {
    let snapshot = Snapshot {
        version: SNAPSHOT_VERSION,
        collections: db
            .collections()
            .map(|(name, collection)| CollectionSnapshot {
                name: name.to_owned(),
                config: collection.config(),
                records: collection.iter().map(|(id, v)| (id, v.to_vec())).collect(),
            })
            .collect(),
    };
    let bytes = postcard::to_stdvec(&snapshot)?;

    // write to a temp file then rename, so a crash mid-write never
    // leaves a half-written snapshot where the good one used to be
    let tmp_path = path.with_extension("snapshot.tmp");
    fs::write(&tmp_path, bytes)?;
    fs::rename(&tmp_path, path)?;
    Ok(())
}

pub(crate) fn load(path: &Path) -> Result<Database> {
    let bytes = fs::read(path)?;
    let snapshot: Snapshot = postcard::from_bytes(&bytes)?;
    if snapshot.version != SNAPSHOT_VERSION {
        return Err(std::io::Error::other(format!(
            "unsupported snapshot version {} (expected {SNAPSHOT_VERSION})",
            snapshot.version
        ))
        .into());
    }

    let mut db = Database::new();
    for saved in snapshot.collections {
        db.create_collection(&saved.name, saved.config)?;
        let collection = db.collection_mut(&saved.name)?;
        for (id, vector) in saved.records {
            collection.upsert(id, vector)?;
        }
    }
    Ok(db)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Metric;

    #[test]
    fn snapshot_round_trips() {
        let path =
            std::env::temp_dir().join(format!("geralt-test-{}.snapshot", std::process::id()));
        let config = CollectionConfig {
            dimension: 2,
            metric: Metric::Cosine,
        };

        let mut db = Database::new();
        db.create_collection("docs", config).unwrap();
        db.collection_mut("docs")
            .unwrap()
            .upsert(7, vec![1.0, 0.0])
            .unwrap();
        db.save_snapshot(&path).unwrap();

        let restored = Database::load_snapshot(&path).unwrap();
        let docs = restored.collection("docs").unwrap();
        assert_eq!(docs.config(), config);
        assert_eq!(docs.search(&[1.0, 0.0], 1).unwrap()[0].id, 7);

        fs::remove_file(path).unwrap();
    }
}
