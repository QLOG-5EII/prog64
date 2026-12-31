//! Defines selection strategies for genetic programming, including tournament selection and top proportion selection

use env::Score;
use rand::{Rng, RngExt};

/// Trait for selection strategies
pub trait SelectionStrategy {
    fn select_parent(&self, scores: &[Score], rng: &mut impl Rng) -> usize;
}

/// Tournament selection strategy
pub struct TournamentSelection {
    pub k: usize,
}

/// Implement the SelectionStrategy trait for TournamentSelection
impl SelectionStrategy for TournamentSelection {
    /// Select a parent using tournament selection from the given scores
    /// The method randomly selects k candidates from the scores and returns the index of the best one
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

/// Top proportion selection strategy
pub struct TopProportionSelection {
    pub p: f32,
}

/// Select a parent from the top p proportion of the population based on scores.
impl SelectionStrategy for TopProportionSelection {
    /// Select a parent from the top p proportion of the population based on scores
    /// The method sorts the scores, selects the top p proportion, and randomly chooses one of them
    fn select_parent(&self, scores: &[Score], rng: &mut impl Rng) -> usize {
        let n = scores.len();
        let mut ranked: Vec<usize> = (0..n).collect();
        ranked.sort_by(|&a, &b| scores[b].partial_cmp(&scores[a]).unwrap());
        let cutoff = ((n as f32 * self.p).ceil() as usize).clamp(1, n);
        let slice = &ranked[..cutoff];
        slice[rng.random_range(0..slice.len())]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use env::pcgrng::PCGRng;

    #[test]
    fn tournament_selection_returns_valid_index() {
        let scores = vec![10.0, 20.0, 30.0, 40.0, 50.0];
        let mut rng = PCGRng::seed(42);
        let strategy = TournamentSelection { k: 3 };

        let selected = strategy.select_parent(&scores, &mut rng);

        assert!(selected < scores.len());
    }

    #[test]
    fn tournament_selection_with_k_one() {
        let scores = vec![10.0, 20.0, 30.0];
        let mut rng = PCGRng::seed(42);
        let strategy = TournamentSelection { k: 1 };

        let selected = strategy.select_parent(&scores, &mut rng);

        assert!(selected < scores.len());
    }

    #[test]
    fn tournament_selection_prefers_higher_scores() {
        let scores = vec![10.0, 20.0, 30.0, 1000.0];
        let strategy = TournamentSelection { k: 100 };
        let mut rng = PCGRng::seed(42);

        for _ in 0..100 {
            let selected = strategy.select_parent(&scores, &mut rng);
            assert!(selected < scores.len());
            assert!(scores[selected] >= 10.0);
        }
    }

    #[test]
    fn tournament_selection_handles_equal_scores() {
        let scores = vec![10.0, 10.0, 10.0, 10.0];
        let mut rng = PCGRng::seed(42);
        let strategy = TournamentSelection { k: 3 };

        let selected = strategy.select_parent(&scores, &mut rng);

        assert!(selected < scores.len());
    }

    #[test]
    fn top_proportion_selection_returns_valid_index() {
        let scores = vec![10.0, 20.0, 30.0, 40.0, 50.0];
        let mut rng = PCGRng::seed(42);
        let strategy = TopProportionSelection { p: 0.5 };

        let selected = strategy.select_parent(&scores, &mut rng);

        assert!(selected < scores.len());
    }

    #[test]
    fn top_proportion_selection_selects_only_from_top_candidates() {
        let scores = vec![10.0, 20.0, 30.0, 40.0, 50.0];
        let mut rng = PCGRng::seed(42);
        let strategy = TopProportionSelection { p: 0.4 };

        for _ in 0..100 {
            let selected = strategy.select_parent(&scores, &mut rng);
            assert!(selected == 3 || selected == 4);
        }
    }

    #[test]
    fn top_proportion_selection_with_full_population() {
        let scores = vec![10.0, 20.0, 30.0, 40.0];
        let mut rng = PCGRng::seed(42);
        let strategy = TopProportionSelection { p: 1.0 };

        let selected = strategy.select_parent(&scores, &mut rng);

        assert!(selected < scores.len());
    }

    #[test]
    fn top_proportion_selection_with_small_proportion() {
        let scores = vec![10.0, 20.0, 30.0, 40.0];
        let mut rng = PCGRng::seed(42);
        let strategy = TopProportionSelection { p: 0.01 };

        let selected = strategy.select_parent(&scores, &mut rng);

        assert_eq!(selected, 3);
    }

    #[test]
    fn top_proportion_selection_with_zero_proportion() {
        let scores = vec![10.0, 20.0, 30.0, 40.0];
        let mut rng = PCGRng::seed(42);
        let strategy = TopProportionSelection { p: 0.0 };

        let selected = strategy.select_parent(&scores, &mut rng);

        assert_eq!(selected, 3);
    }

    #[test]
    fn top_proportion_selection_with_equal_scores() {
        let scores = vec![10.0, 10.0, 10.0, 10.0];
        let mut rng = PCGRng::seed(42);
        let strategy = TopProportionSelection { p: 0.5 };

        let selected = strategy.select_parent(&scores, &mut rng);

        assert!(selected < scores.len());
    }
}
