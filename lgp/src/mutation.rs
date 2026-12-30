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

    fn create_program() -> Program {
        Program::from_genome(0, 4)
    }

    #[test]
    fn single_bit_flip_mutates_program() {
        let mut rng = PCGRng::seed(42);
        let mut program = create_program();
        let original = program.genome();

        SingleBitFlip.mutate(&mut program, &mut rng);

        assert_ne!(program.genome(), original);
        assert_eq!(program.len(), 4);
        assert_eq!((program.genome() ^ original).count_ones(), 1);
    }

    #[test]
    fn bit_flip_rate_zero_does_not_mutate() {
        let mut rng = PCGRng::seed(42);
        let mut program = create_program();
        let original = program.genome();

        BitFlipRate { p: 0.0 }.mutate(&mut program, &mut rng);

        assert_eq!(program.genome(), original);
    }

    #[test]
    fn bit_flip_rate_one_flips_all_active_bits() {
        let mut rng = PCGRng::seed(42);
        let mut program = create_program();
        let original = program.genome();

        BitFlipRate { p: 1.0 }.mutate(&mut program, &mut rng);

        let active_mask = (1u64 << (4 * INSTRUCTION_BITS)) - 1;

        assert_eq!(program.genome(), original ^ active_mask);
        assert_eq!(program.len(), 4);
    }

    #[test]
    fn bit_flip_and_length_mutation_zero_rate_preserves_length() {
        let mut rng = PCGRng::seed(42);
        let mut program = create_program();

        BitFlipAndLengthMutation {
            p: 0.0,
            length_mutation_rate: 0.0,
        }
        .mutate(&mut program, &mut rng);

        assert_eq!(program.len(), 4);
        assert_eq!(program.genome(), 0);
    }

    #[test]
    fn bit_flip_and_length_mutation_one_rate_changes_length() {
        let mut rng = PCGRng::seed(42);
        let mut program = create_program();

        BitFlipAndLengthMutation {
            p: 0.0,
            length_mutation_rate: 1.0,
        }
        .mutate(&mut program, &mut rng);

        assert_ne!(program.len(), 4);
        assert!((1..=PROGRAM_LEN).contains(&program.len()));
    }

    #[test]
    fn bit_flip_and_length_mutation_can_flip_and_change_length() {
        let mut rng = PCGRng::seed(42);
        let mut program = create_program();

        BitFlipAndLengthMutation {
            p: 1.0,
            length_mutation_rate: 1.0,
        }
        .mutate(&mut program, &mut rng);

        assert!((1..=PROGRAM_LEN).contains(&program.len()));
        assert!(program.genome() != 0);
    }
}
