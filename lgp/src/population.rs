//! Population management for genetic programming.
//!
//! Provides functionality for initializing populations, evaluating program
//! fitness, generating new generations through selection and mutation,
//! preserving elite individuals, and saving/loading populations.

use env::{Environment, Score, cartpole::CartPole};
use rand::Rng;

use std::{
    fs::File,
    io::{BufReader, BufWriter},
    path::Path,
};

use crate::{
    mutation::MutationStrategy, program::Program, program::config::PROGRAM_LEN,
    selection::SelectionStrategy,
};

/// Represents a population of genetic programs.
///
/// The population manages program evaluation and evolution using
/// configurable selection and mutation strategies.
pub struct Population<S: SelectionStrategy, M: MutationStrategy> {
    /// The list of programs in the population
    programs: Vec<Program>,
    /// The size of the population
    population_size: usize,
    /// The number of elite programs to retain in each generation
    elite_size: usize,
    /// The selection strategy used to select parents for reproduction
    selection: S,
    /// The mutation strategy used to mutate offspring programs
    mutation: M,
}

/// Prints programs whose fitness scores reach or exceed 500.
///
/// # Arguments
/// * `programs` - Programs evaluated in the generation.
/// * `scores` - Corresponding fitness scores.
/// * `generation` - Current generation index.
fn print_perfect_programs(programs: &[Program], scores: &[Score], generation: usize) {
    for (i, &score) in scores.iter().enumerate() {
        if score >= 500.0 {
            let program = programs[i];

            println!("===============================");
            println!("All programs that hit 500 points in generation {generation}:");
            println!("Program[{i}] = {program}");
            println!("Score = {score}");
        }
    }
}

/// Represents a population of programs for genetic programming
impl<S: SelectionStrategy, M: MutationStrategy> Population<S, M> {
    /// Creates a population of randomly generated programs.
    ///
    /// # Arguments
    /// * `population_size` - Number of individuals to generate.
    /// * `elite_size` - Number of individuals preserved during reproduction.
    /// * `selection` - Parent selection strategy.
    /// * `mutation` - Offspring mutation strategy.
    /// * `rng` - Random number generator.
    pub fn new(
        population_size: usize,
        elite_size: usize,
        selection: S,
        mutation: M,
        rng: &mut impl Rng,
    ) -> Self {
        let programs: Vec<Program> = (0..population_size)
            .map(|_| Program::generate_random_program(rng))
            .collect();
        for program in &programs {
            println!("Generated program: {program}");
        }
        Population {
            programs,
            population_size,
            elite_size,
            selection,
            mutation,
        }
    }

    /// Returns an immutable reference to the current population's programs
    pub fn programs(&self) -> &[Program] {
        &self.programs
    }

    /// Getters for population_size
    pub fn population_size(&self) -> usize {
        self.population_size
    }

    /// Getters for elite_size
    pub fn elite_size(&self) -> usize {
        self.elite_size
    }

    /// Getters for selection strategy
    pub fn selection(&self) -> &S {
        &self.selection
    }

    /// Getters for mutation strategy
    pub fn mutation(&self) -> &M {
        &self.mutation
    }

    /// Evaluates a program in the CartPole environment.
    ///
    /// Executes the program until the episode terminates and returns
    /// the accumulated reward.
    ///
    /// # Arguments
    /// * `program` - Program to evaluate.
    /// * `env` - Environment in which the program is executed.
    /// * `rng` - Random number generator.
    ///
    /// # Returns
    /// Total reward accumulated during the episode.
    fn evaluate_program(program: &Program, env: &mut CartPole, rng: &mut impl Rng) -> Score {
        println!("Evaluating program: {program}");

        let mut total_reward: Score = 0.0;
        let mut state = env.reset(rng);
        loop {
            let action = program.execute(&state);
            let (new_state, reward, done) = env.step(action, rng);
            total_reward += reward;
            state = new_state;
            if done {
                break;
            }
        }
        println!("Program {program} achieved total reward: {total_reward}");
        total_reward
    }

    /// Compares two programs by fitness, preferring shorter programs
    /// when their fitness scores are equal.
    fn compare_programs(&self, a_idx: usize, b_idx: usize, scores: &[Score]) -> std::cmp::Ordering {
        scores[a_idx]
            .total_cmp(&scores[b_idx])
            .then_with(|| self.programs[b_idx].len().cmp(&self.programs[a_idx].len()))
    }

    /// Evaluates every program in the population.
    ///
    /// Each program is executed in the environment, and its fitness
    /// score is collected.
    ///
    /// # Arguments
    /// * `env` - Environment used for evaluation.
    /// * `rng` - Random number generator.
    ///
    /// # Returns
    /// Fitness scores in the same order as the population's programs.
    pub fn evaluate(&self, env: &mut CartPole, rng: &mut impl Rng) -> Vec<Score> {
        let mut scores = Vec::new();

        for program in &self.programs {
            let score = Self::evaluate_program(program, env, rng);
            scores.push(score);
        }

        scores
    }

    /// Generates the next generation using elitism, selection, and mutation.
    ///
    /// The highest-scoring individuals are preserved unchanged.
    /// The remaining population is filled with offspring produced
    /// by selecting parents and applying the configured mutation strategy.
    ///
    /// # Arguments
    /// * `scores` - Fitness scores corresponding to the current population.
    /// * `rng` - Random number generator
    pub fn reproduce(&mut self, scores: &[Score], rng: &mut impl Rng) {
        // 1. Create a list of program indices
        let mut ranked: Vec<usize> = (0..scores.len()).collect();

        ranked.sort_by(|&a, &b| self.compare_programs(b, a, scores));

        // 3. Create the next generation
        let mut next_gen = Vec::new();

        // 4. Keep the best programs
        for i in 0..self.elite_size {
            let best_idx = ranked[i];
            let best_program = self.programs[best_idx];

            next_gen.push(best_program);
        }

        // 5. Fill the remaining population with mutated offspring
        while next_gen.len() < self.population_size {
            let parent_idx = self.selection.select_parent(scores, rng);
            let parent = self.programs[parent_idx];
            let mut child = parent;
            self.mutation.mutate(&mut child, rng);

            // Print muation details using the new Display implementation for Program
            println!("Mutated parent[{parent_idx}] ({parent}) -> child ({child})");

            println!("");
            println!("Parent program: {parent}");
            println!("Child program: {child}");
            println!("");

            next_gen.push(child);
        }

        // 6. Replace the old population
        self.programs = next_gen;
    }

    /// Runs the genetic algorithm for a specified number of generations.
    ///
    /// Each generation is evaluated, and a new generation is produced
    /// through reproduction, except after the final evaluation.
    /// The best program of the final generation is saved in readable format.
    ///
    /// # Arguments
    /// * `env` - Environment used to evaluate programs.
    /// * `rng` - Random number generator.
    /// * `generations` - Number of generations to evaluate.
    ///
    /// # Errors
    /// Returns an error if saving the best program fails
    pub fn run_evolution(
        &mut self,
        env: &mut CartPole,
        rng: &mut impl Rng,
        generations: usize,
    ) -> Result<(), Box<dyn std::error::Error>> {
        for g in 0..generations {
            let scores = self.evaluate(env, rng);

            let lengths: Vec<usize> = self.programs.iter().map(|program| program.len()).collect();

            let min_len = lengths.iter().min().copied().unwrap_or(0);

            let max_len = lengths.iter().max().copied().unwrap_or(0);

            let avg_len = if lengths.is_empty() {
                0.0
            } else {
                lengths.iter().sum::<usize>() as f64 / lengths.len() as f64
            };

            let shortest_perfect = scores
                .iter()
                .enumerate()
                .filter(|(_, score)| **score >= 500.0)
                .map(|(i, _)| self.programs[i].len())
                .min();

            let best = scores.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
            let avg = scores.iter().sum::<f32>() / scores.len() as f32;
            // TODO: Add min, median
            // Add histogram?

            let worst = scores.iter().cloned().fold(f32::INFINITY, f32::min);
            println!(
                "Generation {:>4}: best = {:>8.2}, worst = {:>8.2}, avg = {:>8.2}",
                g, best, worst, avg
            );

            println!(
                "Length: min = {}, max = {}, avg = {:.2}, shortest perfect = {:?}",
                min_len, max_len, avg_len, shortest_perfect
            );

            // For the last generation
            if g == generations - 1 {
                print_perfect_programs(&self.programs, &scores, g);

                if !scores.is_empty() {
                    let best_idx = (0..scores.len())
                        .max_by(|&a, &b| self.compare_programs(a, b, &scores))
                        .unwrap();

                    self.programs[best_idx].save_readable("best_cartpole.lgp")?;
                }

                return Ok(());
            }
            self.reproduce(&scores, rng);
        }
        Ok(())
    }

    /// Evaluates the population and returns the highest-scoring program.
    ///
    /// # Arguments
    /// * `env` - Environment used for evaluation.
    /// * `rng` - Random number generator.
    ///
    /// # Returns
    /// A copy of the best-performing program
    pub fn best_program(&self, env: &mut CartPole, rng: &mut impl Rng) -> Program {
        let scores = self.evaluate(env, rng);

        let best_idx = (0..scores.len())
            .max_by(|&a, &b| self.compare_programs(a, b, &scores))
            .expect("Population must not be empty");

        self.programs[best_idx]
    }

    /// Saves the current population as a JSON file.
    ///
    /// Only the program data is serialized; selection and mutation
    /// strategies are not included.
    ///
    /// # Arguments
    /// * `path` - Destination file path.
    ///
    /// # Errors
    /// Returns an error if the file cannot be created or serialization fails.
    pub fn save_population<P: AsRef<Path>>(
        &self,
        path: P,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let file = File::create(path)?;
        let writer = BufWriter::new(file);

        serde_json::to_writer_pretty(writer, &self.programs)?;

        Ok(())
    }

    /// Loads a population of programs from a JSON file.
    ///
    /// # Arguments
    /// * `path` - Source file path.
    ///
    /// # Returns
    /// A vector containing the loaded programs.
    ///
    /// # Errors
    /// Returns an error if the file cannot be opened, the JSON is invalid,
    /// or one or more programs fail deserialization
    pub fn load_population<P: AsRef<Path>>(
        path: P,
    ) -> Result<Vec<Program>, Box<dyn std::error::Error>> {
        let file = File::open(path)?;
        let reader = BufReader::new(file);

        let programs: Vec<Program> = serde_json::from_reader(reader)?;
        Ok(programs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::mutation::{BitFlipRate, MutationStrategy, SingleBitFlip};
    use crate::program::Program;
    use crate::selection::{SelectionStrategy, TournamentSelection};

    use env::cartpole::CartPole;
    use env::pcgrng::PCGRng;

    use rand::Rng;
    use std::cell::Cell;

    // ==== HELERS ====
    struct FixedSelection {
        index: usize,
    }

    impl SelectionStrategy for FixedSelection {
        fn select_parent(&self, _scores: &[Score], _rng: &mut impl Rng) -> usize {
            self.index
        }
    }

    /// Counts number of mutations
    struct CountingMutation {
        calls: Cell<usize>,
    }

    impl CountingMutation {
        fn new() -> Self {
            Self {
                calls: Cell::new(0),
            }
        }
    }

    impl MutationStrategy for CountingMutation {
        fn mutate(&self, _program: &mut Program, _rng: &mut impl Rng) {
            self.calls.set(self.calls.get() + 1);
        }
    }

    /// Creates a population
    fn make_population(
        programs: Vec<Program>,
        elite_size: usize,
        selection_index: usize,
    ) -> Population<FixedSelection, CountingMutation> {
        let population_size = programs.len();

        Population {
            programs,
            population_size,
            elite_size,
            selection: FixedSelection {
                index: selection_index,
            },
            mutation: CountingMutation::new(),
        }
    }

    /// Creates a program with known genome
    fn make_program(genome: u64) -> Program {
        Program::from_genome(genome, 1)
    }

    // Contructor and getter tests
    #[test]
    fn create_population() {
        let mut rng = PCGRng::seed(42);

        let population = Population::new(
            10,
            2,
            TournamentSelection { k: 3 },
            BitFlipRate { p: 0.0 },
            &mut rng,
        );

        assert_eq!(population.population_size(), 10);
        assert_eq!(population.elite_size(), 2);
        assert_eq!(population.programs().len(), 10);
    }

    #[test]
    fn getter_strategy() {
        let mut rng = PCGRng::seed(42);

        let population = Population::new(
            5,
            1,
            TournamentSelection { k: 4 },
            BitFlipRate { p: 0.25 },
            &mut rng,
        );

        assert_eq!(population.selection().k, 4);
        assert!((population.mutation().p - 0.25).abs() < f32::EPSILON);
    }

    // Evaluation test
    #[test]
    fn evaluate_test() {
        let mut rng = PCGRng::seed(42);

        let population = Population::new(
            5,
            1,
            TournamentSelection { k: 2 },
            BitFlipRate { p: 0.0 },
            &mut rng,
        );

        let mut env = CartPole::default();

        let scores = population.evaluate(&mut env, &mut rng);

        assert_eq!(scores.len(), population.population_size());

        for score in scores {
            assert!(score >= 1.0);
            assert!(score <= 500.0);
        }
    }

    // Reproduction tests

    #[test]
    fn reproduce_test() {
        let programs = vec![make_program(1), make_program(2), make_program(3)];

        let mut population = make_population(programs.clone(), 1, 0);
        let mut rng = PCGRng::seed(42);

        // Program 2 has the highest score
        let scores = vec![10.0, 30.0, 20.0];

        population.reproduce(&scores, &mut rng);

        // Population size unchanged
        assert_eq!(population.programs().len(), 3);

        // Best program is elite
        assert_eq!(population.programs()[0].genome(), programs[1].genome());

        // Remaining individuals come from parent 0
        assert_eq!(population.programs()[1].genome(), programs[0].genome());

        assert_eq!(population.programs()[2].genome(), programs[0].genome());

        // Two children from mutation
        assert_eq!(population.mutation.calls.get(), 2);
    }

    #[test]
    fn reproduce_with_zero_elites() {
        let programs = vec![make_program(1), make_program(2), make_program(3)];

        // Select parent 2
        let mut population = make_population(programs.clone(), 0, 2);
        let mut rng = PCGRng::seed(42);

        let scores = vec![10.0, 30.0, 20.0];

        population.reproduce(&scores, &mut rng);

        assert_eq!(population.programs().len(), 3);

        // All children come from parent 2
        for program in population.programs() {
            assert_eq!(program.genome(), programs[2].genome());
        }

        assert_eq!(population.mutation.calls.get(), 3);
    }

    #[test]
    fn reproduce_when_every_program_is_elite() {
        let programs = vec![make_program(1), make_program(2), make_program(3)];

        let mut population = make_population(programs, 3, 0);
        let mut rng = PCGRng::seed(42);

        let scores = vec![10.0, 30.0, 20.0];

        population.reproduce(&scores, &mut rng);

        assert_eq!(population.programs().len(), 3);

        // Expected ranking: program 2, program 3, program 1.
        assert_eq!(population.programs()[0].genome(), 2);
        assert_eq!(population.programs()[1].genome(), 3);
        assert_eq!(population.programs()[2].genome(), 1);

        // No offspring were created, so mutation was never called.
        assert_eq!(population.mutation.calls.get(), 0);
    }

    // Evolution
    #[test]
    fn run_evolution_test() {
        let programs = vec![
            make_program(1),
            make_program(2),
            make_program(3),
            make_program(4),
        ];

        let mut population = make_population(programs, 1, 0);

        let mut env = CartPole::default();
        let mut rng = PCGRng::seed(42);

        population.run_evolution(&mut env, &mut rng, 3);

        assert_eq!(population.programs().len(), 4);

        assert_eq!(population.mutation.calls.get(), 6);
    }

    #[test]
    fn run_evolution_with_0_generations() {
        let programs = vec![make_program(1), make_program(2)];

        let mut population = make_population(programs, 1, 0);

        let mut env = CartPole::default();
        let mut rng = PCGRng::seed(42);

        population.run_evolution(&mut env, &mut rng, 0);

        assert_eq!(population.programs().len(), 2);
        assert_eq!(population.mutation.calls.get(), 0);
    }

    #[test]
    fn best_program_test() {
        let programs = vec![make_program(1), make_program(2), make_program(3)];

        let population = make_population(programs, 1, 0);

        let mut env1 = CartPole::default();
        let mut rng1 = PCGRng::seed(42);

        let scores = population.evaluate(&mut env1, &mut rng1);

        let mut expected_idx = 0;

        for i in 1..scores.len() {
            if scores[i] > scores[expected_idx] {
                expected_idx = i;
            }
        }

        let expected_genome = population.programs()[expected_idx].genome();

        let mut env2 = CartPole::default();
        let mut rng2 = PCGRng::seed(42);

        let best = population.best_program(&mut env2, &mut rng2);

        assert_eq!(best.genome(), expected_genome);
    }

    #[test]
    fn print_perfect_programs_when_score_is_500() {
        let programs = vec![Program::from_genome(1, 1), Program::from_genome(2, 1)];

        let scores = vec![500.0, 100.0];

        print_perfect_programs(&programs, &scores, 2);
    }

    #[test]
    fn print_perfect_programs_when_no_score_reaches_500() {
        let programs = vec![Program::from_genome(1, 1), Program::from_genome(2, 1)];

        let scores = vec![100.0, 450.0];

        print_perfect_programs(&programs, &scores, 2);
    }

    #[test]
    fn run_evolution_saves_best_program() {
        let programs = vec![make_program(1), make_program(2), make_program(3)];

        let mut population = make_population(programs, 1, 0);

        let mut env = CartPole::default();
        let mut rng = PCGRng::seed(42);

        let path = "best_cartpole.lgp";

        population.run_evolution(&mut env, &mut rng, 1).unwrap();

        assert!(std::path::Path::new(path).exists());
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn save_population_test() {
        let programs = vec![make_program(1), make_program(2), make_program(3)];

        let population = make_population(programs.clone(), 1, 0);

        let path = "test_population.json";

        population.save_population(path).unwrap();

        assert!(std::path::Path::new(path).exists());

        let loaded = Population::<FixedSelection, CountingMutation>::load_population(path).unwrap();

        assert_eq!(loaded.len(), programs.len());

        for (saved, original) in loaded.iter().zip(programs.iter()) {
            assert_eq!(saved.genome(), original.genome());
        }

        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn save_population_invalid_path() {
        let programs = vec![make_program(1)];
        let population = make_population(programs, 1, 0);

        let result = population.save_population("/invalid_directory/test_population.json");

        assert!(result.is_err());
    }

    #[test]
    fn load_population_test() {
        let programs = vec![make_program(1), make_program(2), make_program(3)];

        let path = "test_load_population.json";

        let file = std::fs::File::create(path).unwrap();
        serde_json::to_writer_pretty(file, &programs).unwrap();

        let loaded = Population::<FixedSelection, CountingMutation>::load_population(path).unwrap();

        assert_eq!(loaded.len(), programs.len());

        for (loaded_program, original_program) in loaded.iter().zip(programs.iter()) {
            assert_eq!(loaded_program.genome(), original_program.genome());
        }

        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn load_population_file_not_found() {
        let path = "this_file_does_not_exist.json";

        let result = Population::<FixedSelection, CountingMutation>::load_population(path);

        assert!(result.is_err());
    }

    #[test]
    fn run_evolution_with_empty_population() {
        let programs = vec![];

        let mut population = make_population(programs, 0, 0);

        let mut env = CartPole::default();
        let mut rng = PCGRng::seed(42);

        let result = population.run_evolution(&mut env, &mut rng, 1);

        assert!(result.is_ok());
        assert_eq!(population.programs().len(), 0);
    }

    #[test]
    fn load_population_invalid_program_length() {
        let invalid_json = format!(r#"[{{"genome": 1, "len": {}}}]"#, PROGRAM_LEN + 1);

        let path = "invalid_population.json";

        std::fs::write(path, invalid_json).unwrap();

        let result = Population::<FixedSelection, CountingMutation>::load_population(path);

        assert!(result.is_err());

        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn shorter_program_wins_when_scores_are_equal() {
        let short = Program::from_genome(1, 1);
        let long = Program::from_genome(2, 3);

        let population = make_population(vec![long, short], 1, 0);

        let scores = vec![500.0, 500.0];

        let best = population.compare_programs(1, 0, &scores);

        assert_eq!(best, std::cmp::Ordering::Greater);
    }
}
