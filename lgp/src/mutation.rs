//! Mutation strategies for genetic programming.
//!
//! Provides interchangeable strategies for modifying program genomes,
//! including single-bit mutation, probabilistic bit mutation, and
//! program-length mutation.
use crate::program::Program;
use rand::{Rng, RngExt};

/// Defines a strategy for mutating a genetic program.
///
/// Implementors modify a program in place using the provided
/// random number generator.
pub trait MutationStrategy {
    /// Applies the mutation strategy to a program.
    ///
    /// # Arguments
    /// * `program` - Mutable program to modify.
    /// * `rng` - Random number generator.
    fn mutate(&self, program: &mut Program, rng: &mut impl Rng);
}

/// Mutation strategy that flips one randomly selected active bit.
#[derive(Debug)]
pub struct SingleBitFlip;

/// Applies a single-bit mutation to the program.
impl MutationStrategy for SingleBitFlip {
    /// Mutate the program by flipping a single random bit in its genome.
    fn mutate(&self, program: &mut Program, rng: &mut impl Rng) {
        program.mutate(rng);
    }
}

/// Mutation strategy that independently flips each active bit
/// with a specified probability.
#[derive(Debug)]
pub struct BitFlipRate {
    /// Probability of flipping each active bit, in the range `[0, 1]`.
    pub p: f32,
}

/// Implement the MutationStrategy trait for BitFlipRate
impl MutationStrategy for BitFlipRate {
    /// Mutate the program by flipping bits in its genome with a given probability
    fn mutate(&self, program: &mut Program, rng: &mut impl Rng) {
        program.mutate_with_rate(rng, self.p);
    }
}

/// Mutation strategy combining probabilistic bit flips and
/// program-length mutation.
#[derive(Debug)]
pub struct BitFlipAndLengthMutation {
    /// Probability of flipping each bit in the program's genome, in range [0,1]
    pub p: f32,
    /// Probability of changing the length of the program, in range [0, 1]
    pub length_mutation_rate: f32,
}

impl MutationStrategy for BitFlipAndLengthMutation {
    /// Mutate the program by flipping bits with a given probability and potentially changing its length.
    fn mutate(&self, program: &mut Program, rng: &mut impl Rng) {
        program.mutate_with_rate(rng, self.p);

        if rng.random_bool(self.length_mutation_rate as f64) {
            program.mutate_length(rng);
        }
    }
}

/// Single-point crossover strategy.
///
/// `p` represents the crossover probability or position, depending
/// on the intended crossover implementation.
#[derive(Debug)]
pub struct CrossOverSinglePoint {
    pub p: f32,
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
