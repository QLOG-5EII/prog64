use rand::{Rng, RngExt};
use crate::program::Program;
use env::{cartpole::CartPole, Environment, Score};

pub struct Population(Vec<Program>);

impl Population {
    const POPULATION_SIZE: usize = 100;
    const MAX_NB_INSTRUCTIONS: usize = 4;
    const ELITE_SIZE: usize = 10;
    const TOURNAMENT_K: usize = 5;

    pub fn new(rng: &mut impl Rng) -> Self {
        let programs = (0..Self::POPULATION_SIZE)
            .map(|_| Program::generate_random_program(rng, Self::MAX_NB_INSTRUCTIONS))
            .collect();
        Population(programs)
    }

    fn evaluate_program(program: &Program, env: &mut CartPole, rng: &mut impl Rng) -> Score {
        let mut total_reward: Score = 0.0;
        let mut state = env.reset(rng);
        loop {
            let action = program.execute(&state);
            let (new_state, reward, done) = env.step(action, rng);
            total_reward += reward;
            state = new_state;
            if done { break; }
        }
        total_reward
    }

    pub fn evaluate(&self, env: &mut CartPole, rng: &mut impl Rng) -> Vec<Score> {
        self.0.iter()
            .map(|p| Self::evaluate_program(p, env, rng))
            .collect()
    }

    // Tournament selection: returns index of best among K random candidates
    fn tournament_select(scores: &[Score], rng: &mut impl Rng) -> usize {
        let n = scores.len();
        let mut best = rng.random_range(0..n);
        for _ in 1..Self::TOURNAMENT_K {
            let candidate = rng.random_range(0..n);
            if scores[candidate] > scores[best] {
                best = candidate;
            }
        }
        best
    }

    pub fn reproduce(&self, scores: &[Score], rng: &mut impl Rng) -> Population {
        // Sort indices best-to-worst for elitism
        let mut ranked: Vec<usize> = (0..scores.len()).collect();
        ranked.sort_by(|&a, &b| scores[b].partial_cmp(&scores[a]).unwrap());

        let mut next_gen: Vec<Program> = Vec::with_capacity(Self::POPULATION_SIZE);

        // Carry elite forward unchanged so we never lose the best solutions
        for &i in ranked.iter().take(Self::ELITE_SIZE) {
            next_gen.push(self.0[i].clone());
        }

        // Fill the rest: clone a fit parent, then mutate the clone
        while next_gen.len() < Self::POPULATION_SIZE {
            let parent_idx = Self::tournament_select(scores, rng);
            let mut child = self.0[parent_idx].clone();
            child.mutate(rng);
            next_gen.push(child);
        }

        Population(next_gen)
    }

    pub fn run_evolution(&mut self, env: &mut CartPole, rng: &mut impl Rng, generations: usize) {
        for g in 0..generations {
            let scores = self.evaluate(env, rng);
            let best = scores.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
            let avg = scores.iter().sum::<f32>() / scores.len() as f32;
            println!("Gen {:>4}: best = {:>8.2}  avg = {:>8.2}", g, best, avg);
            *self = self.reproduce(&scores, rng);
        }
    }

    pub fn best_program(&self, env: &mut CartPole, rng: &mut impl Rng) -> &Program {
        let scores = self.evaluate(env, rng);
        let best_idx = scores
            .iter()
            .enumerate()
            .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap())
            .map(|(i, _)| i)
            .unwrap();
        &self.0[best_idx]
    }
}
