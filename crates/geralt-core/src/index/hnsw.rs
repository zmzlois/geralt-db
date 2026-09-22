//! hnsw (hierarchical navigable small world) — the next index to build.
//!
//! the plan, so whoever picks this up has a map:
//! - a multi-layer proximity graph. each vector lands on layer 0 and on
//!   higher layers with exponentially shrinking probability.
//! - search greedily walks down from the top layer, then does a beam search
//!   (width `ef_search`) on layer 0.
//! - params to expose: `m` (edges per node), `ef_construction`, `ef_search`.
//! - implement [`super::VectorIndex`], then measure recall against
//!   [`super::FlatIndex`] on the same data.
//!
//! paper: malkov & yashunin, https://arxiv.org/abs/1603.09320
