/* CartPole Reinforcement Learning via Genetic Programming
 * 
 * Institution: INSA Rennes
 * Course: Software Quality
 * 
 * Authors:
 *  - Joao Pedro CAVALCANTE
 *  - Rayat GUIGMA
 */


use env::{cartpole::CartPole, pcgrng::PCGRng};
mod evaluation;
mod execution;
mod instruction;
mod interpreteur;
mod mutation;
mod selection;

use crate::mutation::{mutate_population, random_population};
use crate::selection::select_population;
use crate::evaluation::evaluate_nb_episode;


// training parameters
const POPULATION_SIZE: usize = 32;           // program population size
const NUMBER_GENERATIONS: usize = 100;       // number of training generations
const NUMBER_EPISODES: usize = 15;           // number of episodes per score assessment
const MUTATION_PROBABILITY: f64 = 0.3;       // probability of a bit to be flipped (during mutation)
const BASE_SEED: u64 = 42;                   // base training seed

fn main() {
    let mut environment = CartPole::default();
    let mut rng = PCGRng::seed(BASE_SEED);
    let mut population: Vec<u64> = random_population(POPULATION_SIZE, &mut rng);
    let mut seed: u64 = BASE_SEED;

    // model training (genetic programming)
    for generation in 0..NUMBER_GENERATIONS {
        seed = BASE_SEED + (generation as u64);         // one single unique seed per generation

        println!("-------------- training generation #{} --------------", generation + 1);

        rng = PCGRng::seed(seed);

        // selection step
        let best_fit_population: Vec<u64> = select_population(&population, &mut environment, NUMBER_EPISODES, seed);

        // mutation step
        population = mutate_population(&best_fit_population, POPULATION_SIZE, MUTATION_PROBABILITY, &mut rng);
    }

    println!("\nTraining completed\n");

    let optimal_program: u64 = population[0];

    println!("Optimal program (DEC): {}", optimal_program);
    println!("Optimal program (BIN): {:#066b}", optimal_program);
    println!("Score: {}", evaluate_nb_episode(population[0], &mut environment, NUMBER_EPISODES, seed));
}
