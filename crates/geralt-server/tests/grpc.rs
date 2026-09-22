//! the grpc api, tested in-process: a real tonic server on a random port,
//! called through the generated client exactly like an external app would.

use std::sync::{Arc, RwLock};

use geralt_core::Database;
use geralt_server::proto::{
    self, CreateCollectionRequest, DeleteRequest, DropCollectionRequest, Point, SearchRequest,
    UpsertRequest, geralt_client::GeraltClient,
};
use tokio::net::TcpListener;
use tonic::{Code, transport::Channel};

type Client = GeraltClient<Channel>;

/// start a fresh empty server and connect a client to it.
/// the server task dies with the test's runtime, no cleanup needed.
async fn start_server() -> Client {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let db = Arc::new(RwLock::new(Database::new()));
    tokio::spawn(geralt_server::serve(listener, db, std::future::pending()));
    GeraltClient::connect(format!("http://{addr}")).await.unwrap()
}

fn create_request(name: &str, dimension: u32, metric: proto::Metric) -> CreateCollectionRequest {
    CreateCollectionRequest { name: name.into(), dimension, metric: metric.into() }
}

fn point(id: u64, vector: &[f32]) -> Point {
    Point { id, vector: vector.to_vec() }
}

async fn create(client: &mut Client, name: &str, dimension: u32) {
    client.create_collection(create_request(name, dimension, proto::Metric::Euclidean)).await.unwrap();
}

async fn upsert(client: &mut Client, collection: &str, points: Vec<Point>) -> Result<u64, tonic::Status> {
    let request = UpsertRequest { collection: collection.into(), points };
    Ok(client.upsert(request).await?.into_inner().upserted)
}

async fn search(client: &mut Client, collection: &str, vector: &[f32], limit: u32) -> Result<Vec<u64>, tonic::Status> {
    let request = SearchRequest { collection: collection.into(), vector: vector.to_vec(), limit };
    let hits = client.search(request).await?.into_inner().hits;
    Ok(hits.into_iter().map(|hit| hit.id).collect())
}

#[tokio::test]
async fn create_upsert_search_happy_path() {
    let mut client = start_server().await;
    create(&mut client, "docs", 2).await;

    let upserted = upsert(&mut client, "docs", vec![point(1, &[0.0, 0.0]), point(2, &[9.0, 9.0]), point(3, &[1.0, 1.0])])
        .await
        .unwrap();

    assert_eq!(upserted, 3);
    assert_eq!(search(&mut client, "docs", &[0.0, 0.0], 2).await.unwrap(), vec![1, 3]);
}

#[tokio::test]
async fn search_returns_distances_closest_first() {
    let mut client = start_server().await;
    create(&mut client, "docs", 2).await;
    upsert(&mut client, "docs", vec![point(1, &[3.0, 4.0]), point(2, &[0.0, 0.0])]).await.unwrap();

    let request = SearchRequest { collection: "docs".into(), vector: vec![0.0, 0.0], limit: 2 };
    let hits = client.search(request).await.unwrap().into_inner().hits;

    let pairs: Vec<_> = hits.iter().map(|hit| (hit.id, hit.distance)).collect();
    assert_eq!(pairs, vec![(2, 0.0), (1, 5.0)]);
}

#[tokio::test]
async fn duplicate_collection_is_already_exists() {
    let mut client = start_server().await;
    create(&mut client, "docs", 2).await;

    let status = client.create_collection(create_request("docs", 2, proto::Metric::Cosine)).await.unwrap_err();
    assert_eq!(status.code(), Code::AlreadyExists);
}

#[tokio::test]
async fn bad_create_requests_are_invalid_argument() {
    let mut client = start_server().await;
    let bad_requests = [
        create_request("", 2, proto::Metric::Cosine),
        create_request("docs", 0, proto::Metric::Cosine),
        create_request("docs", 2, proto::Metric::Unspecified),
    ];

    for request in bad_requests {
        let status = client.create_collection(request.clone()).await.unwrap_err();
        assert_eq!(status.code(), Code::InvalidArgument, "{request:?}");
    }
}

#[tokio::test]
async fn unknown_collection_is_not_found_everywhere() {
    let mut client = start_server().await;

    let codes = [
        upsert(&mut client, "nope", vec![point(1, &[0.0])]).await.unwrap_err().code(),
        search(&mut client, "nope", &[0.0], 1).await.unwrap_err().code(),
        client.delete(DeleteRequest { collection: "nope".into(), ids: vec![1] }).await.unwrap_err().code(),
        client.drop_collection(DropCollectionRequest { name: "nope".into() }).await.unwrap_err().code(),
    ];
    assert_eq!(codes, [Code::NotFound; 4]);
}

#[tokio::test]
async fn bad_upsert_batch_is_rejected_and_not_applied() {
    let mut client = start_server().await;
    create(&mut client, "docs", 2).await;

    let status = upsert(&mut client, "docs", vec![point(1, &[0.0, 0.0]), point(2, &[1.0])]).await.unwrap_err();

    assert_eq!(status.code(), Code::InvalidArgument);
    assert!(search(&mut client, "docs", &[0.0, 0.0], 10).await.unwrap().is_empty());
}

#[tokio::test]
async fn wrong_query_dimension_is_invalid_argument() {
    let mut client = start_server().await;
    create(&mut client, "docs", 2).await;

    let status = search(&mut client, "docs", &[0.0, 0.0, 0.0], 1).await.unwrap_err();
    assert_eq!(status.code(), Code::InvalidArgument);
}

#[tokio::test]
async fn upserted_counts_points_received_even_with_repeated_ids() {
    let mut client = start_server().await;
    create(&mut client, "docs", 1).await;

    let upserted = upsert(&mut client, "docs", vec![point(1, &[0.0]), point(1, &[9.0])]).await.unwrap();

    assert_eq!(upserted, 2);
    // only one vector is stored, and it's the last one sent
    assert_eq!(search(&mut client, "docs", &[9.0], 10).await.unwrap(), vec![1]);
}

#[tokio::test]
async fn delete_counts_only_ids_that_existed() {
    let mut client = start_server().await;
    create(&mut client, "docs", 1).await;
    upsert(&mut client, "docs", vec![point(1, &[0.0]), point(2, &[1.0])]).await.unwrap();

    let request = DeleteRequest { collection: "docs".into(), ids: vec![1, 42] };
    let deleted = client.delete(request).await.unwrap().into_inner().deleted;

    assert_eq!(deleted, 1);
    assert_eq!(search(&mut client, "docs", &[0.0], 10).await.unwrap(), vec![2]);
}

#[tokio::test]
async fn dropped_collection_is_gone() {
    let mut client = start_server().await;
    create(&mut client, "docs", 1).await;

    client.drop_collection(DropCollectionRequest { name: "docs".into() }).await.unwrap();

    let status = search(&mut client, "docs", &[0.0], 1).await.unwrap_err();
    assert_eq!(status.code(), Code::NotFound);
}
