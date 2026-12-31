use crate::evaluation::evaluate_population;
use crate::CartPole;

/// # Description
///
/// Selects half the population containing the best-scoring programs
///
/// # Parameters
///
/// - `program_population`: base population
/// - `environment`: `CartPole` environment
/// - `number_episodes`: number of episodes over which every program is scored
/// - `seed`: seed used to assess every program of this generation
///
/// # Return value
///
/// A `Vec<u64>` vector of the selected population whose length is half the
/// length of the original population
pub fn select_population(program_population: &Vec<u64>, environment: &mut CartPole, number_episodes: usize, seed: u64) -> Vec<u64> {
    let scores = evaluate_population(program_population, environment, number_episodes, seed);

    // vector of tuples (program, corresponding_score)
    let mut program_scores: Vec<(u64, f32)> = program_population.iter().copied().zip(scores).collect();

    // sort by score (highest-scoring first)
    program_scores.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());

    // print scoring results
    for (program, score) in &program_scores {
        println!("Program {program} \t score {score}");
    }

    // takes half the original population
    let best_fit_population_size = program_population.len() / 2;
    program_scores.into_iter().take(best_fit_population_size).map(|(program, _)| program).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use env::cartpole::CartPole;

    #[test]
    // selects a population
    fn test_select_population() {
        let mut environment = CartPole::default();
        let population: Vec<u64> = vec![0x0123_4567_89AB_CDEF,
                                        0xFEDC_BA98_7654_3210,
                                        0x7777_7777_8888_8888,
                                        0x4545_4545_4545_4545,
                                        0x9A9A_9A9A_9B9B_9B9B,
                                        0x6BB6_9CC9_6BB6_9CC9];

        let selected_population = select_population(&population, &mut environment, 100, 123456789);
        println!();

        for (index, program) in selected_population.iter().enumerate() {
            println!("Survivor #{} \t Program {program}", index + 1);
        }

        assert!(selected_population.len() > 0);
    }

    #[test]
    // checks if the selected population size is exactly half the original population size
    fn test_selected_population_size() {
        let mut environment = CartPole::default();
        let population: Vec<u64> = vec![1, 2, 3, 4, 5, 6];

        let selected_population = select_population(&population, &mut environment, 3, 10);

        assert_eq!(selected_population.len(), population.len() / 2);
    }

    #[test]
    // checks if all programs in the selected population came from the original population
    fn test_selected_population_inclusion() {
        let mut environment = CartPole::default();
        let population: Vec<u64> = vec![1, 2, 3, 4, 5, 6];

        let selected_population = select_population(&population, &mut environment, 3, 10);

        for program in &selected_population {
            assert!(population.contains(program));
        }
    }

    #[test]
    // checks if equal seeds generate equal selection
    fn test_selection_determinism() {
        let population: Vec<u64> = vec![1, 2, 3, 4, 5, 6];

        let mut environment_a = CartPole::default();
        let mut environment_b = CartPole::default();

        let selected_a = select_population(&population, &mut environment_a, 5, 10);
        let selected_b = select_population(&population, &mut environment_b, 5, 10);

        assert_eq!(selected_a, selected_b);
    }
}