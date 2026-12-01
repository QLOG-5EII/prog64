use env::{Environment, Score, cartpole::CartPole};
use rand::Rng;

use crate::mutation::MutationStrategy;
use crate::program::Program;
use crate::selection::SelectionStrategy;

pub struct Population<S: SelectionStrategy, M: MutationStrategy> {
    programs: Vec<Program>,
    population_size: usize,
    elite_size: usize,
    selection: S,
    mutation: M,
}

impl<S: SelectionStrategy, M: MutationStrategy> Population<S, M> {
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
            // Print genome in binary format
            println!("Generated program with genome: {:#066b}", program.genome());
            for (i, instr) in program.decode_instructions().iter().enumerate() {
                println!("  [{i}] {instr}");
            }
        }
        Population {
            programs,
            population_size,
            elite_size,
            selection,
            mutation,
        }
    }

    /// Getters
    pub fn programs(&self) -> &[Program] {
        &self.programs
    }

    pub fn population_size(&self) -> usize {
        self.population_size
    }

    pub fn elite_size(&self) -> usize {
        self.elite_size
    }

    pub fn selection(&self) -> &S {
        &self.selection
    }

    pub fn mutation(&self) -> &M {
        &self.mutation
    }

    fn evaluate_program(program: &Program, env: &mut CartPole, rng: &mut impl Rng) -> Score {
        println!("Evaluating program with genome: {:#066b}", program.genome());
        for (i, instr) in program.decode_instructions().iter().enumerate() {
            println!("  [{i}] {instr}");
        }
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
        println!(
            "Program with genome {:#066b} achieved total reward: {}",
            program.genome(),
            total_reward
        );
        println!("");
        total_reward
    }

    pub fn evaluate(&self, env: &mut CartPole, rng: &mut impl Rng) -> Vec<Score> {
        /// Evalutaet every genome in the population and return score vector
        let mut scores = Vec::new();

        for program in &self.programs {
            let score = Self::evaluate_program(program, env, rng);
            scores.push(score);
        }

        scores
    }

    pub fn reproduce(&mut self, scores: &[Score], rng: &mut impl Rng) {
        /// Reproduce the next generation of programs based on the scores of the current generation
        // 1. Create a list of program indices
        let mut ranked: Vec<usize> = (0..scores.len()).collect();

        // 2. Sort indices by score high->low
        ranked.sort_by(|&a, &b| scores[b].partial_cmp(&scores[a]).unwrap());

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

            println!(
                "Mutated parent[{parent_idx}] ({:#066b}) -> child ({:#066b})",
                parent.genome(),
                child.genome()
            );
            for (i, instr) in parent.decode_instructions().iter().enumerate() {
                println!("  before [{i}] {instr}");
            }
            println!("");
            for (i, instr) in child.decode_instructions().iter().enumerate() {
                println!("  after  [{i}] {instr}");
            }

            next_gen.push(child);
        }

        // 6. Replace the old population
        self.programs = next_gen;
    }

    /// Run the evolution process for a given number of generations
    pub fn run_evolution(&mut self, env: &mut CartPole, rng: &mut impl Rng, generations: usize) {
        for g in 0..generations {
            let scores = self.evaluate(env, rng);
            let best = scores.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
            let avg = scores.iter().sum::<f32>() / scores.len() as f32;
            // TODO: Add min, median
            // Add histogram?

            let worst = scores.iter().cloned().fold(f32::INFINITY, f32::min);
            println!(
                "Generation {:>4}: best = {:>8.2}, worst = {:>8.2}, avg = {:>8.2}",
                g, best, worst, avg
            );

            if g == generations - 1 {
                // Print all programs that hit 500 points
                for (i, &score) in scores.iter().enumerate() {
                    if score >= 500.0 {
                        let program = self.programs[i];
                        println!("===============================");
                        println!("All programs that hit 500 points in generation {g}:");
                        println!(
                            "Program[{i}] with genome {:#066b} achieved score: {}",
                            program.genome(),
                            score
                        );
                        for (j, instr) in program.decode_instructions().iter().enumerate() {
                            println!("  [{j}] {instr}");
                        }
                    }
                }

                return;
            }
            self.reproduce(&scores, rng);
        }
    }

    pub fn best_program(&self, env: &mut CartPole, rng: &mut impl Rng) -> Program {
        let scores = self.evaluate(env, rng);
        let mut best_idx = 0;

        for i in 1..scores.len() {
            if scores[i] > scores[best_idx] {
                best_idx = i;
            }
        }

        self.programs[best_idx]
    }
}
