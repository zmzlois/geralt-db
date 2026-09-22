//! geralt-server as a library, so integration tests can start the real
//! grpc service in-process. `main.rs` is just env config around [`serve`].

pub mod service;

use std::future::Future;
use std::sync::{Arc, RwLock};

use geralt_core::Database;
use tokio::net::TcpListener;
use tokio_stream::wrappers::TcpListenerStream;

pub use service::proto;
use service::{GeraltService, proto::geralt_server::GeraltServer};

/// serve `db` over grpc on an already-bound listener until `shutdown` resolves.
///
/// taking a listener (not an address) lets callers bind port 0 and read the
/// real port back, which is how tests avoid port clashes.
pub async fn serve(
    listener: TcpListener,
    db: Arc<RwLock<Database>>,
    shutdown: impl Future<Output = ()>,
) -> Result<(), tonic::transport::Error> {
    tonic::transport::Server::builder()
        .add_service(GeraltServer::new(GeraltService::new(db)))
        .serve_with_incoming_shutdown(TcpListenerStream::new(listener), shutdown)
        .await
}
