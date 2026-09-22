# geralt-db

a vector database in rust.

```
crates/
├── geralt-core/     protocol-agnostic engine: collections, indexes, distance, snapshots
└── geralt-server/   grpc server (tonic) wrapping the core
    └── proto/geralt.proto   the wire protocol (package geralt.v1)
```

## run

needs `protoc` (`brew install protobuf`).

```sh
cargo test
cargo run -p geralt-server        # listens on 127.0.0.1:50051
```

env vars: `GERALT_ADDR` (listen address), `GERALT_SNAPSHOT` (snapshot file,
loaded on start, saved on ctrl-c).

## try it with grpcurl

```sh
alias gq='grpcurl -plaintext -import-path crates/geralt-server/proto -proto geralt.proto'
gq -d '{"name":"docs","dimension":3,"metric":"METRIC_COSINE"}' 127.0.0.1:50051 geralt.v1.Geralt/CreateCollection
gq -d '{"collection":"docs","points":[{"id":1,"vector":[1,0,0]}]}' 127.0.0.1:50051 geralt.v1.Geralt/Upsert
gq -d '{"collection":"docs","vector":[1,0,0],"limit":5}' 127.0.0.1:50051 geralt.v1.Geralt/Search
```

## roadmap

- [x] flat (exact) index behind the `VectorIndex` trait
- [x] snapshot persistence
- [ ] hnsw index (see `crates/geralt-core/src/index/hnsw.rs`)
- [ ] write-ahead log so writes between snapshots survive a crash
- [ ] payload/metadata + filtered search
