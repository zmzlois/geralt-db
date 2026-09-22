//! geralt-core: the storage and search engine behind geralt-db.
//!
//! this crate knows nothing about networking. servers (grpc today, maybe
//! postgres-wire later) wrap a [`Database`] and translate requests into calls here.

pub mod collection;
pub mod database;
pub mod distance;
pub mod error;
pub mod index;
pub mod storage;

pub use collection::{Collection, CollectionConfig};
pub use database::Database;
pub use distance::Metric;
pub use error::{GeraltError, Result};
pub use index::{SearchHit, VectorId, VectorIndex};
