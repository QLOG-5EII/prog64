//! Program representation and manipulation

use rand::{Rng, RngExt};
use std::fmt;

use super::config;
use super::instruction::{Instruction, OpCode, Operand};
use super::interpreter;

/// Program is a fixed-length sequence of instructions, represented as a u64 genome.
#[derive(Clone, Copy, Debug)]
pub struct Program {
    genome: u64,
    len: usize,
}

/// Implement methods for Program
impl Program {
    /// Create a new Program with the given genome and length.
    pub fn from_genome(genome: u64, len: usize) -> Program {
        // Clamp len to be within [1, PROGRAM_LEN]
        let len = len.clamp(1, config::PROGRAM_LEN);

        // Create a new Program with the given genome and length.
        let mut prog = Program { genome, len: 0 };
        prog.set_len(len);
        prog
    }

    /// Set the length of the program, clamped to [1, PROGRAM_LEN].
    pub fn set_len(&mut self, len: usize) {
        let len = len.clamp(1, config::PROGRAM_LEN);

        // Clear the bits beyond the new length
        let active_bits = (len * config::INSTRUCTION_BITS as usize) as u32;
        let active_mask = if active_bits >= 64 {
            u64::MAX
        } else {
            (1u64 << active_bits) - 1
        };
        self.genome &= active_mask;
        self.len = len;
    }

    /// Return the number of active bits in genome
    /// Since each program has a variable number of instructions
    fn active_bits(&self) -> usize {
        self.len * config::INSTRUCTION_BITS as usize
    }

    /// Get the genome of the program.
    pub fn genome(&self) -> u64 {
        self.genome
    }

    /// Get the length of the program.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Check if the program is empty.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Decode the program (u64)into a vector of instructions.
    pub fn decode_instructions(&self) -> Vec<Instruction> {
        (0..self.len)
            .map(|i| {
                let shift = config::slot_offset(i);
                let bits =
                    ((self.genome >> shift) & ((1u64 << config::INSTRUCTION_BITS) - 1)) as u16;
                Instruction::decode(bits)
            })
            .collect()
    }

    /// Convert vector of instructions into Program (u64)
    pub fn from_instructions(instructions: &[Instruction]) -> Program {
        let mut genome: u64 = 0;
        for (i, &instr) in instructions.iter().enumerate() {
            genome |= (instr.encode() as u64) << config::slot_offset(i);
        }
        Program {
            genome,
            len: instructions.len(),
        }
    }

    pub fn generate_random_program(rng: &mut impl Rng) -> Program {
        let len = rng.random_range(1..=config::PROGRAM_LEN);
        let instructions: Vec<Instruction> = (0..len).map(|_| random_instruction(rng)).collect();
        Program::from_instructions(&instructions)
    }

    pub fn execute(&self, state: &[f32]) -> f32 {
        interpreter::run(&self.decode_instructions(), state)
    }

    /// Flip a single random bit in the genome, among the active bits (up to self.len * INSTRUCTION_BITS)
    pub fn mutate(&mut self, rng: &mut impl Rng) {
        let mutable_bits = self.active_bits();
        if mutable_bits == 0 {
            return;
        }
        let bit = rng.random_range(0..mutable_bits);
        self.genome ^= 1u64 << bit;
    }

    // Flip bits with probability
    pub fn mutate_with_rate(&mut self, rng: &mut impl Rng, p: f32) {
        const MUTABLE_BITS: usize = config::PROGRAM_LEN * config::INSTRUCTION_BITS as usize;
        for bit in 0..MUTABLE_BITS {
            if rng.random_bool(p as f64) {
                self.genome ^= 1u64 << bit;
            }
        }
    }

    // Randomly change the length of the program by +1 or -1, clamped to [1, PROGRAM_LEN]
    pub fn mutate_length(&mut self, rng: &mut impl Rng) {
        // Randomly decide to increase or decrease length
        let delta: isize = if rng.random_bool(0.5) { 1 } else { -1 };

        // Calculate the new length, clamped to [1, PROGRAM_LEN]
        let next_len = (self.len as isize + delta).clamp(1, config::PROGRAM_LEN as isize) as usize;
        if next_len > self.len {
            // New length is bigger, fill the newly added slot(s) with random instructions
            for i in self.len..next_len {
                let instr = random_instruction(rng);
                let shift = config::slot_offset(i);
                let mask = ((1u64 << config::INSTRUCTION_BITS) - 1) << shift;
                self.genome = (self.genome & !mask) | ((instr.encode() as u64) << shift);
            }
            self.len = next_len;
        } else {
            // New length is smaller, just truncate the program
            self.set_len(next_len);
        }
    }
}

/// Display function for Program, showing the length and each instruction in a human-readable format, and raw binary code
impl fmt::Display for Program {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Program (length: {}):", self.len)?;
        for (i, instruction) in self.decode_instructions().iter().enumerate() {
            writeln!(f, "  {}: {}", i, instruction)?;
        }
        writeln!(f, "  Raw genome: {:#066b}", self.genome)?;
        Ok(())
    }
}

fn random_instruction(rng: &mut impl Rng) -> Instruction {
    let op = OpCode::from_bits(rng.random_range(0..config::NUM_OPCODES));
    let dst = rng.random_range(0..config::NUM_REGISTERS);
    Instruction::new(op, dst, random_operand(rng), random_operand(rng))
}

// Randomly choose an operand, either an input or a register
fn random_operand(rng: &mut impl Rng) -> Operand {
    let max_index = config::NUM_REGISTERS.max(config::NUM_INPUTS);
    let index = rng.random_range(0..max_index);
    if rng.random_bool(0.5) {
        Operand::Register(index % config::NUM_REGISTERS)
    } else {
        Operand::Input(index % config::NUM_INPUTS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn execute_matches_hand_decoded_example() {
        let instructions = [
            Instruction::new(OpCode::Add, 0, Operand::Input(0), Operand::Input(1)),
            Instruction::new(OpCode::Subtract, 1, Operand::Input(2), Operand::Input(3)),
            Instruction::new(OpCode::Add, 2, Operand::Register(0), Operand::Register(0)),
            Instruction::new(OpCode::Add, 2, Operand::Register(0), Operand::Register(0)),
            Instruction::new(OpCode::Add, 2, Operand::Register(0), Operand::Register(0)),
        ];
        let program = Program::from_instructions(&instructions);
        assert_eq!(program.execute(&[1.0, 2.0, 3.0, 4.0]), 3.0);
    }
}
