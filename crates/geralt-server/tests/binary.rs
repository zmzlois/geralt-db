//! black-box test of the real `geralt-server` binary: env config, the
//! snapshot saved on ctrl-c, and the snapshot loaded again on restart.
//! unix only because it sends SIGINT through the `kill` command.
#![cfg(unix)]

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};

use geralt_server::proto::{
    CreateCollectionRequest, Metric, Point, SearchRequest, UpsertRequest,
    geralt_client::GeraltClient,
};

/// a running server process plus the address it actually bound.
struct ServerProcess {
    child: Child,
    addr: String,
}

impl ServerProcess {
    /// start the binary on a free port and wait until it says it's listening.
    fn start(snapshot: &Path) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_geralt-server"))
            .env("GERALT_ADDR", "127.0.0.1:0")
            .env("GERALT_SNAPSHOT", snapshot)
            .stdout(Stdio::piped())
            .spawn()
            .expect("failed to start geralt-server");

        // the server prints "geralt-db listening on <addr>" once bound
        let stdout = BufReader::new(child.stdout.take().unwrap());
        let addr = stdout
            .lines()
            .map(|line| line.unwrap())
            .find_map(|line| line.strip_prefix("geralt-db listening on ").map(str::to_owned))
            .expect("server exited before listening");

        Self { child, addr }
    }

    /// send ctrl-c and wait for a clean exit.
    fn stop(mut self) {
        let status = Command::new("kill").args(["-INT", &self.child.id().to_string()]).status().unwrap();
        assert!(status.success(), "failed to signal server");
        assert!(self.child.wait().unwrap().success(), "server did not exit cleanly");
    }
}

#[tokio::test]
async fn snapshot_survives_a_restart() {
    let dir = tempfile::TempDir::new().unwrap();
    let snapshot = dir.path().join("geralt.snapshot");

    // first run: write data, then shut down, which should save the snapshot
    let server = ServerProcess::start(&snapshot);
    let mut client = GeraltClient::connect(format!("http://{}", server.addr)).await.unwrap();
    client
        .create_collection(CreateCollectionRequest { name: "docs".into(), dimension: 2, metric: Metric::Cosine.into() })
        .await
        .unwrap();
    let points = vec![Point { id: 1, vector: vec![1.0, 0.0] }, Point { id: 2, vector: vec![0.0, 1.0] }];
    client.upsert(UpsertRequest { collection: "docs".into(), points }).await.unwrap();
    drop(client);
    server.stop();
    assert!(snapshot.exists(), "shutdown should have written the snapshot");

    // second run: the data should be back
    let server = ServerProcess::start(&snapshot);
    let mut client = GeraltClient::connect(format!("http://{}", server.addr)).await.unwrap();
    let request = SearchRequest { collection: "docs".into(), vector: vec![0.0, 1.0], limit: 1 };
    let hits = client.search(request).await.unwrap().into_inner().hits;
    drop(client);
    server.stop();

    assert_eq!(hits.iter().map(|hit| hit.id).collect::<Vec<_>>(), vec![2]);
}
