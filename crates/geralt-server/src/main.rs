//! geralt-server: serves a geralt-core database over grpc.
//!
//! config via env vars:
//! - `GERALT_ADDR`     listen address (default 127.0.0.1:50051, port 0 = any free port)
//! - `GERALT_SNAPSHOT` snapshot file, loaded on start, saved on shutdown
//!   (default ./geralt.snapshot)

use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

use geralt_core::Database;
use tokio::net::TcpListener;

const DEFAULT_ADDR: &str = "127.0.0.1:50051";
const DEFAULT_SNAPSHOT: &str = "geralt.snapshot";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let snapshot_path = PathBuf::from(env_or("GERALT_SNAPSHOT", DEFAULT_SNAPSHOT));
    let db = Arc::new(RwLock::new(open_database(&snapshot_path)?));

    let listener = TcpListener::bind(env_or("GERALT_ADDR", DEFAULT_ADDR)).await?;
    // print the real bound address, the binary test reads the port from this line
    println!("geralt-db listening on {}", listener.local_addr()?);
    geralt_server::serve(listener, Arc::clone(&db), shutdown_signal()).await?;

    // server has stopped taking requests, safe to persist
    println!("saving snapshot to {}", snapshot_path.display());
    db.read().expect("database lock poisoned").save_snapshot(&snapshot_path)?;
    Ok(())
}

/// load the snapshot if there is one, otherwise start empty.
fn open_database(path: &Path) -> geralt_core::Result<Database> {
    if path.exists() {
        println!("loading snapshot from {}", path.display());
        Database::load_snapshot(path)
    } else {
        Ok(Database::new())
    }
}

async fn shutdown_signal() {
    tokio::signal::ctrl_c().await.expect("failed to listen for ctrl-c");
}

fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_owned())
}
