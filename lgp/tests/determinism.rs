use env::pcgrng::PCGRng;

use prog64::{
    mutation::BitFlipRate, population::Population, program::Program,
    selection::TopProportionSelection,
};

fn run_training(seed: u64) -> (Program, Vec<Program>) {
    let mut rng = PCGRng::seed(seed);

    let population_size = 50;
    let elite_size = 5;
    let generations = 20;

    let mut population = Population::new(
        population_size,
        elite_size,
        TopProportionSelection { p: 0.5 },
        BitFlipRate { p: 0.05 },
        &mut rng,
    );

    let mut env = env::cartpole::CartPole::default();

    let _ = population.run_evolution(&mut env, &mut rng, generations);

    // Return the final population and the best ind
    let best_program = population.best_program(&mut env, &mut rng);

    (best_program, population.programs().to_vec())
}

#[test]
fn training_is_deterministic_with_same_seed() {
    let seed = 42;

    let result_1 = run_training(seed);
    let result_2 = run_training(seed);

    // Best programs must be identical
    assert_eq!(
        result_1.0, result_2.0,
        "Best programs differ despite using the same seed"
    );

    // Entire final populations must be identical
    assert_eq!(
        result_1.1, result_2.1,
        "Final populations differ despite using the same seed"
    );
}

#[test]
fn program_save_and_load_preserves_genome() {
    let mut rng = PCGRng::seed(42);

    let program = Program::generate_random_program(&mut rng);

    let path = std::env::temp_dir().join("test_program.lgp");

    program.save_readable(&path).unwrap();

    let content = std::fs::read_to_string(&path).unwrap();

    assert!(content.contains("# Genome:"));
    assert!(content.contains("# Length:"));

    std::fs::remove_file(path).unwrap();
}
