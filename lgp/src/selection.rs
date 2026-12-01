use env::Score;
use rand::{Rng, RngExt};

pub trait SelectionStrategy {
    fn select_parent(&self, scores: &[Score], rng: &mut impl Rng) -> usize;
}

pub struct TournamentSelection {
    pub k: usize,
}

impl SelectionStrategy for TournamentSelection {
    fn select_parent(&self, scores: &[Score], rng: &mut impl Rng) -> usize {
        let n = scores.len();
        let mut best = rng.random_range(0..n);
        for _ in 1..self.k {
            let candidate = rng.random_range(0..n);
            if scores[candidate] > scores[best] {
                best = candidate;
            }
        }
        best
    }
}

pub struct TopProportionSelection {
    pub p: f32,
}

/// Select a parent from the top p proportion of the population based on scores.
impl SelectionStrategy for TopProportionSelection {
    fn select_parent(&self, scores: &[Score], rng: &mut impl Rng) -> usize {
        let n = scores.len();
        let mut ranked: Vec<usize> = (0..n).collect();
        ranked.sort_by(|&a, &b| scores[b].partial_cmp(&scores[a]).unwrap());
        let cutoff = ((n as f32 * self.p).ceil() as usize).clamp(1, n);
        let slice = &ranked[..cutoff];
        slice[rng.random_range(0..slice.len())]
    }
}
