use serde::{Deserialize, Serialize};

/// how "far apart" two vectors are. every metric returns a distance where
/// lower means closer, so the index can always sort ascending.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Metric {
    /// 1 - cosine similarity, range [0, 2].
    Cosine,
    /// straight-line (l2) distance.
    Euclidean,
    /// negated dot product, so bigger similarity = smaller distance.
    DotProduct,
}

impl Metric {
    /// distance between two vectors of equal length.
    pub fn distance(self, a: &[f32], b: &[f32]) -> f32 {
        debug_assert_eq!(a.len(), b.len());
        match self {
            Metric::Cosine => cosine_distance(a, b),
            Metric::Euclidean => euclidean_distance(a, b),
            Metric::DotProduct => -dot(a, b),
        }
    }
}

fn dot(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn euclidean_distance(a: &[f32], b: &[f32]) -> f32 {
    a.iter()
        .zip(b)
        .map(|(x, y)| (x - y).powi(2))
        .sum::<f32>()
        .sqrt()
}

fn cosine_distance(a: &[f32], b: &[f32]) -> f32 {
    let norms = dot(a, a).sqrt() * dot(b, b).sqrt();
    // a zero vector has no direction, treat it as maximally unrelated
    if norms == 0.0 {
        return 1.0;
    }
    1.0 - dot(a, b) / norms
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identical_vectors_have_zero_cosine_distance() {
        let v = [1.0, 2.0, 3.0];
        assert!(Metric::Cosine.distance(&v, &v).abs() < 1e-6);
    }

    #[test]
    fn euclidean_matches_pythagoras() {
        assert_eq!(Metric::Euclidean.distance(&[0.0, 0.0], &[3.0, 4.0]), 5.0);
    }

    #[test]
    fn dot_product_prefers_larger_similarity() {
        let q = [1.0, 0.0];
        assert!(
            Metric::DotProduct.distance(&q, &[2.0, 0.0])
                < Metric::DotProduct.distance(&q, &[1.0, 0.0])
        );
    }
}
