//! Mutation strategies for genetic programming

use crate::program::Program;
use rand::{Rng, RngExt};

pub trait MutationStrategy {
    fn mutate(&self, program: &mut Program, rng: &mut impl Rng);
}

// 1. MutationStrategy
pub struct SingleBitFlip;

impl MutationStrategy for SingleBitFlip {
    fn mutate(&self, program: &mut Program, rng: &mut impl Rng) {
        program.mutate(rng);
    }
}

// 2. MutationStrategy
pub struct BitFlipRate {
    pub p: f32,
}

impl MutationStrategy for BitFlipRate {
    fn mutate(&self, program: &mut Program, rng: &mut impl Rng) {
        program.mutate_with_rate(rng, self.p);
    }
}

/// 3. MutationStrategy: Bit flip with rate and length mutation
pub struct BitFlipAndLengthMutation {
    pub p: f32,
    pub length_mutation_rate: f32,
}

impl MutationStrategy for BitFlipAndLengthMutation {
    fn mutate(&self, program: &mut Program, rng: &mut impl Rng) {
        program.mutate_with_rate(rng, self.p);

        if rng.random_bool(self.length_mutation_rate as f64) {
            program.mutate_length(rng);
        }
    }
}

pub struct CrossOverSinglePoint {
    pub p: f32, // Position of crossover point, in range [0.0, 1.0]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::program::config::{INSTRUCTION_BITS, PROGRAM_LEN};
    use env::pcgrng::PCGRng;

}
