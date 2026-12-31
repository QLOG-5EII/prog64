#[path = "../src/instruction.rs"]
mod instruction;
#[path = "../src/interpreteur.rs"]
mod interpreteur;
#[path = "../src/execution.rs"]
mod execution;
#[path = "../src/evaluation.rs"]
mod evaluation;
#[path = "../src/selection.rs"]
mod selection;
#[path = "../src/mutation.rs"]
mod mutation;

use env::{cartpole::CartPole, pcgrng::PCGRng};

use evaluation::evaluate_nb_episode;
use mutation::{mutate_population, random_population};
use selection::select_population;

const POPULATION_SIZE: usize = 20;
const NUMBER_EPISODES: usize = 10;
const MUTATION_PROBABILITY: f64 = 0.2;


/// checks if population size is preserved after a single generation (selection + mutation)
#[test]
fn one_generation_size_preservation() {
    let mut rng = PCGRng::seed(1);
    let population = random_population(POPULATION_SIZE, &mut rng);
    let mut environment = CartPole::default();

    let best_fit_population = select_population(&population, &mut environment, NUMBER_EPISODES, 1);
    assert_eq!(best_fit_population.len(), POPULATION_SIZE / 2);

    let mut mutation_rng = PCGRng::seed(1);
    let next_population = mutate_population(&best_fit_population, POPULATION_SIZE, MUTATION_PROBABILITY, &mut mutation_rng);

    assert_eq!(next_population.len(), POPULATION_SIZE);
}


/// checks if population size is preserved after many generations
#[test]
fn several_generations_size_preservation() {
    let mut rng = PCGRng::seed(2);
    let mut population = random_population(POPULATION_SIZE, &mut rng);
    let mut environment = CartPole::default();

    for generation in 0..10 {
        let seed = 100 + generation;

        let best_fit_population = select_population(&population, &mut environment, NUMBER_EPISODES, seed);
        assert_eq!(best_fit_population.len(), POPULATION_SIZE / 2);

        let mut mutation_rng = PCGRng::seed(seed);
        population = mutate_population(&best_fit_population, POPULATION_SIZE, MUTATION_PROBABILITY, &mut mutation_rng);

        assert_eq!(population.len(), POPULATION_SIZE);
    }
}


/// checks if equal base seeds generate equal populations after several generations
#[test]
fn output_population_reproducibility() {
    fn run() -> Vec<u64> {
        let mut rng = PCGRng::seed(7);
        let mut population = random_population(POPULATION_SIZE, &mut rng);
        let mut environment = CartPole::default();

        for generation in 0..4 {
            let seed = 7 + generation;
            let best_fit_population = select_population(&population, &mut environment, NUMBER_EPISODES, seed);
            let mut mutation_rng = PCGRng::seed(seed);
            population = mutate_population(&best_fit_population, POPULATION_SIZE, MUTATION_PROBABILITY, &mut mutation_rng);
        }

        population
    }

    assert_eq!(run(), run());
}