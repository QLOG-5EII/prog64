#[path = "../src/selection.rs"]
mod selection;
#[path = "../src/interpreteur.rs"]
mod interpreteur;
#[path = "../src/execution.rs"]
mod execution;
#[path = "../src/evaluation.rs"]
mod evaluation;
#[path = "../src/mutation.rs"]
mod mutation;
#[path = "../src/instruction.rs"]
mod instruction;

use env::{cartpole::CartPole, pcgrng::PCGRng};

use mutation::{mutate_population, random_population};
use selection::select_population;

const POPULATION_SIZE: usize = 20;
const NUMBER_EPISODES: usize = 10;
const MUTATION_PROBABILITY: f64 = 0.2;


#[test]
// trains the model over one generation
fn train_model_one_generation() {
    let mut rng = PCGRng::seed(112233);
    let population = random_population(POPULATION_SIZE, &mut rng);
    let mut environment = CartPole::default();    

    let best_fit_population = select_population(&population, &mut environment, NUMBER_EPISODES, 10);

    let mut mutation_rng = PCGRng::seed(112233);
    let mutated_population = mutate_population(&best_fit_population, POPULATION_SIZE, MUTATION_PROBABILITY, &mut mutation_rng);

    println!("\n------------ original population ------------");
    for (index, program) in population.iter().enumerate() {
        println!("#{} \t Program {:#066b} ({program})", index + 1, program);
    }

    println!("\n------------ mutated  population ------------");
    for (index, program) in mutated_population.iter().enumerate() {
        println!("#{} \t Program {:#066b} ({program})", index + 1, program);
    }
}


#[test]
// checks if population size is preserved between generations (selection + mutation)
fn generation_size_preservation() {
    let mut rng = PCGRng::seed(1);
    let population = random_population(POPULATION_SIZE, &mut rng);
    let mut environment = CartPole::default();

    let best_fit_population = select_population(&population, &mut environment, NUMBER_EPISODES, 1);
    assert_eq!(best_fit_population.len(), POPULATION_SIZE / 2);

    let mut mutation_rng = PCGRng::seed(1);
    let mutated_population = mutate_population(&best_fit_population, POPULATION_SIZE, MUTATION_PROBABILITY, &mut mutation_rng);

    assert_eq!(mutated_population.len(), POPULATION_SIZE);
}


#[test]
// checks if equal base seeds generate equal populations after several generations
fn generation_reproducibility() {
    fn train_model() -> Vec<u64> {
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

    assert_eq!(train_model(), train_model());
}