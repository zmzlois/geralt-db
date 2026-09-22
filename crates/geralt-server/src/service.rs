//! the grpc service: translate proto messages <-> geralt-core calls.
//! no database logic lives here, only conversion and locking.

use std::sync::{Arc, RwLock, RwLockReadGuard, RwLockWriteGuard};

use geralt_core::{CollectionConfig, Database, GeraltError, Metric};
use tonic::{Request, Response, Status};

pub mod proto {
    tonic::include_proto!("geralt.v1");
}

use proto::geralt_server::Geralt;

pub struct GeraltService {
    db: Arc<RwLock<Database>>,
}

impl GeraltService {
    pub fn new(db: Arc<RwLock<Database>>) -> Self {
        Self { db }
    }

    fn read(&self) -> Result<RwLockReadGuard<'_, Database>, Status> {
        self.db
            .read()
            .map_err(|_| Status::internal("database lock poisoned"))
    }

    fn write(&self) -> Result<RwLockWriteGuard<'_, Database>, Status> {
        self.db
            .write()
            .map_err(|_| Status::internal("database lock poisoned"))
    }
}

#[tonic::async_trait]
impl Geralt for GeraltService {
    async fn create_collection(
        &self,
        request: Request<proto::CreateCollectionRequest>,
    ) -> Result<Response<proto::CreateCollectionResponse>, Status> {
        let req = request.into_inner();
        let config = CollectionConfig {
            dimension: req.dimension as usize,
            metric: metric_from_proto(req.metric)?,
        };
        self.write()?
            .create_collection(&req.name, config)
            .map_err(to_status)?;
        Ok(Response::new(proto::CreateCollectionResponse {}))
    }

    async fn drop_collection(
        &self,
        request: Request<proto::DropCollectionRequest>,
    ) -> Result<Response<proto::DropCollectionResponse>, Status> {
        let req = request.into_inner();
        self.write()?
            .drop_collection(&req.name)
            .map_err(to_status)?;
        Ok(Response::new(proto::DropCollectionResponse {}))
    }

    async fn upsert(
        &self,
        request: Request<proto::UpsertRequest>,
    ) -> Result<Response<proto::UpsertResponse>, Status> {
        let req = request.into_inner();
        let points: Vec<_> = req.points.into_iter().map(|p| (p.id, p.vector)).collect();
        let upserted = points.len() as u64;

        let mut db = self.write()?;
        db.collection_mut(&req.collection)
            .and_then(|collection| collection.upsert_many(points))
            .map_err(to_status)?;
        Ok(Response::new(proto::UpsertResponse { upserted }))
    }

    async fn delete(
        &self,
        request: Request<proto::DeleteRequest>,
    ) -> Result<Response<proto::DeleteResponse>, Status> {
        let req = request.into_inner();
        let mut db = self.write()?;
        let collection = db.collection_mut(&req.collection).map_err(to_status)?;
        let deleted = req
            .ids
            .into_iter()
            .filter(|&id| collection.remove(id))
            .count() as u64;
        Ok(Response::new(proto::DeleteResponse { deleted }))
    }

    async fn search(
        &self,
        request: Request<proto::SearchRequest>,
    ) -> Result<Response<proto::SearchResponse>, Status> {
        let req = request.into_inner();
        let hits = self
            .read()?
            .collection(&req.collection)
            .and_then(|collection| collection.search(&req.vector, req.limit as usize))
            .map_err(to_status)?
            .into_iter()
            .map(|hit| proto::SearchHit {
                id: hit.id,
                distance: hit.distance,
            })
            .collect();
        Ok(Response::new(proto::SearchResponse { hits }))
    }
}

fn metric_from_proto(value: i32) -> Result<Metric, Status> {
    match proto::Metric::try_from(value) {
        Ok(proto::Metric::Cosine) => Ok(Metric::Cosine),
        Ok(proto::Metric::Euclidean) => Ok(Metric::Euclidean),
        Ok(proto::Metric::DotProduct) => Ok(Metric::DotProduct),
        _ => Err(Status::invalid_argument("metric must be set")),
    }
}

/// map core errors onto grpc status codes so clients can branch on them.
fn to_status(err: GeraltError) -> Status {
    let message = err.to_string();
    match err {
        GeraltError::CollectionNotFound(_) => Status::not_found(message),
        GeraltError::CollectionExists(_) => Status::already_exists(message),
        GeraltError::DimensionMismatch { .. }
        | GeraltError::InvalidDimension
        | GeraltError::InvalidName => {
            Status::invalid_argument(message)
        }
        GeraltError::Io(_) | GeraltError::Encoding(_) => Status::internal(message),
    }
}
