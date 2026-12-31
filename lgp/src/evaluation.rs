use crate::execution::execute_programme_64b;
use crate::interpreteur::decode_instruction_64b;

use env::{Environment, cartpole::CartPole, pcgrng::PCGRng};


/// Evaluates a program over a single episodes
///
/// # Parameters
///
/// - `program`: program used to evaluate the episode
/// - `env`: `CartPole` environment
/// - `rng`: random number generator
///
/// # Return value
///
/// The episode final score
pub fn evaluate_episode(program: u64, env: &mut CartPole, rng: &mut PCGRng) -> f32 {
    let instructions = decode_instruction_64b(program);
    let mut score = 0.0;

    let mut state = env.reset(rng);     // reset state

    loop {
        let mut registre = [0.0; 4];    // initialization
        let registers = execute_programme_64b(&instructions, &mut registre, &state);

        let output = registers[0];
        let action = if output >= 0.0 { 1.0 } else { -1.0 };

        let (next_state, reward, done) = env.step(action, rng);

        score += reward;
        state = next_state;

        if done {
            break;
        }
    }

    score
}


/// Evaluates a program over several episodes
///
/// # Parameters
///
/// - `program`: program used to evaluate the episode
/// - `env`: `CartPole` environment
/// - `nb_episodes`: number of episodes to be executed
/// - `seed`: seed used for the random number generator
///
/// # Return value
///
/// A score averaged over all episodes
pub fn evaluate_nb_episode(program: u64, env: &mut CartPole, nb_episodes: usize, seed: u64) -> f32 {
    let mut rng = PCGRng::seed(seed);
    let mut total = 0.0;
    for _ in 0..nb_episodes {
        total += evaluate_episode(program, env, &mut rng);
    }
    let score_final = total / nb_episodes as f32;

    score_final
}


/// Evaluates a population over many episodes
///
/// # Parameters
///
/// - `population`: population to be evaluated
/// - `env`: `CartPole` environment
/// - `nb_episodes`: number of episodes to be executed
/// - `seed`: seed used for the random number generator
///
/// # Return value
///
/// A `Vec<u64>` vector of scores averaged over all episodes
pub fn evaluate_population(population: &[u64], env: &mut CartPole, nb_episodes: usize, seed: u64) -> Vec<f32> {
    let mut score_final: Vec<f32> = Vec::new();

    for &program in population {
        let score = evaluate_nb_episode(program, env, nb_episodes, seed);

        score_final.push(score);
    }

    score_final
}

#[cfg(test)]
mod tests {
    use super::*;
    use env::cartpole::CartPole;
    use env::pcgrng::PCGRng;

    #[test]
    // evaluates the score of a program over a single episode
    fn test_evaluate_episode() {
        let mut cartpole = CartPole::default();
        let mut rng = PCGRng::seed(0);

        let program: u64 = 0b1100110010000110001110011101110101100010100100000011001101001111;

        let score = evaluate_episode(program, &mut cartpole, &mut rng);

        println!("Score: {}", score);
    }

    #[test]
    // evaluates the score of a program over several episodes
    fn test_evaluate_nb_episode() {
        let mut cartpole = CartPole::default();

        let program: u64 = 0b1100110010000110001110011101110101100010100100000011001101001111;

        let nb_episodes = 15;
        let seed = 0;

        let score = evaluate_nb_episode(program, &mut cartpole, nb_episodes, seed);

        println!("Average score over {} episodes: {}", nb_episodes, score);

        assert!(score.is_finite());
    }

    #[test]
    // checks if equal seeds generate equal scores for a single program
    fn test_evaluate_nb_episode_deux() {
        let program: u64 = 0b1100110010000110001110011101110101100010100100000011001101001111;

        let mut cartpole1 = CartPole::default();
        let mut cartpole2 = CartPole::default();

        let score1 = evaluate_nb_episode(program, &mut cartpole1, 15, 10);
        let score2 = evaluate_nb_episode(program, &mut cartpole2, 15, 10);

        assert_eq!(score1, score2);
    }

    #[test]
    // evaluates a whole population
    fn test_evaluate_population() {
        let population: Vec<u64> = vec![
            0,
            0b1100110010000110001110011101110101100010100100000011001101001111,
            0b1110101010101010101010101111111010101010101010101010111111101010,
            0,
        ];

        let mut cartpole = CartPole::default();

        let nb_episodes = 15;
        let seed = 10;

        let fitness = evaluate_population(&population, &mut cartpole, nb_episodes, seed);

        // checks if population size is preserved
        assert_eq!(fitness.len(), population.len());

        // checks if all scores are valid
        for score in &fitness {
            assert!(score.is_finite());
        }

        println!("Evaluation results:");

        for (i, score) in fitness.iter().enumerate() {
            println!("Program #{}\t Fitness: {}", i, score);
        }
    }
}
