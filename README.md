# geralt-db

Vector database written in rust for multi-modal data.


## architecture

```mermaid
flowchart LR
    client[any grpc client] -->|geralt.v1 over http/2| server
    subgraph geralt-server
        server[service.rs<br/>proto ↔ core, locking]
    end
    subgraph geralt-core
        db[Database] --> col[Collection<br/>dimension checks]
        col --> idx[VectorIndex trait]
        idx --> flat[FlatIndex]
        idx --> hnsw[HnswIndex]
        db --> snap[storage.rs<br/>snapshots]
    end
    server --> db
    snap --> disk[(geralt.snapshot)]
```

```
crates/
├── geralt-core/            the engine: collections, indexes, distance metrics, snapshots
│   ├── src/
│   └── tests/              integration tests, one file per area
└── geralt-server/          grpc server (tonic) wrapping the core
    ├── proto/geralt.proto  the wire protocol, package geralt.v1
    ├── src/lib.rs          serve(): usable in-process by tests
    ├── src/main.rs         env config, snapshot load on start / save on ctrl-c
    └── tests/              grpc tests + a real-binary restart test
```

## data model

- **collection**: a named set of vectors. its **dimension** and distance
  **metric** are fixed when it's created.
- **point**: a `u64` id plus a vector. inserting an id that already exists
  replaces its vector.
- **metrics**: `cosine`, `euclidean` and `dot_product`. every metric returns a
  distance where lower means closer.

## api (grpc, `geralt.v1.Geralt`)

| rpc | what it does | errors |
|---|---|---|
| `CreateCollection` | name + dimension + metric | `AlreadyExists`, `InvalidArgument` (empty name, zero dimension, no metric) |
| `DropCollection` | removes a collection and its vectors | `NotFound` |
| `Upsert` | batch insert/replace, all or nothing | `NotFound`, `InvalidArgument` (wrong dimension) |
| `Delete` | removes ids, returns how many existed | `NotFound` |
| `Search` | `limit` closest points, closest first | `NotFound`, `InvalidArgument` (wrong dimension) |

## run

needs `protoc` (`brew install protobuf`).

```sh
cargo run -p geralt-server        # listens on 127.0.0.1:50051
```

| env var | default | meaning |
|---|---|---|
| `GERALT_ADDR` | `127.0.0.1:50051` | listen address, port `0` picks any free port |
| `GERALT_SNAPSHOT` | `geralt.snapshot` | loaded on start if present, saved on ctrl-c |

### try it with grpcurl

```sh
alias gq='grpcurl -plaintext -import-path crates/geralt-server/proto -proto geralt.proto'
gq -d '{"name":"docs","dimension":3,"metric":"METRIC_COSINE"}' 127.0.0.1:50051 geralt.v1.Geralt/CreateCollection
gq -d '{"collection":"docs","points":[{"id":1,"vector":[1,0,0]}]}' 127.0.0.1:50051 geralt.v1.Geralt/Upsert
gq -d '{"collection":"docs","vector":[1,0,0],"limit":5}' 127.0.0.1:50051 geralt.v1.Geralt/Search
```

## tests

```sh
cargo test
```

tests live in each crate's `tests/` folder, never inline in `src/`. shared
helpers go in `tests/common/mod.rs`.

- `geralt-core/tests`: collection, database, distance, flat index, hnsw
  index and snapshot behaviour, tested through the public api.
  `hnsw_index.rs` measures recall against the exact flat index.
- `geralt-server/tests/grpc.rs`: every rpc and error code, against a real
  server started in-process on a random port.
- `geralt-server/tests/binary.rs`: starts the real binary, stops it with
  ctrl-c, restarts it and checks the data survived (unix only).

## status

- [x] flat (exact) index behind the `VectorIndex` trait
- [x] cosine, euclidean and dot-product metrics
- [x] snapshot persistence (atomic write, versioned format)
- [x] grpc server with typed error codes
- [x] test suite for everything above
- [x] hnsw index, recall@10 checked against flat (≥ 0.93 on 64-dim data)
- [ ] let collections choose hnsw vs flat (proto + snapshot format change)
- [ ] write-ahead log so writes between snapshots survive a crash
- [ ] payload/metadata + filtered search
