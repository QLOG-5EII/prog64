use rand::{Rng, RngExt};

use super::config;
use super::instruction::{Instruction, OpCode, Operand};
use super::interpreter;

#[derive(Clone, Copy, Debug)]
pub struct Program {
    genome: u64
}

impl Program {
    pub fn from_genome(genome: u64) -> Program {
        Program { genome }
    }

    pub fn genome(&self) -> u64 {
        self.genome
    }

    fn decode_instructions(&self) -> Vec<Instruction> {
        (0..config::PROGRAM_LEN)
            .map(|i| {
                let shift = config::slot_offset(i);
                let bits = ((self.genome >> shift) & ((1u64 << config::INSTRUCTION_BITS) - 1)) as u16;
                Instruction::decode(bits)
            })
            .collect()
    }

    fn from_instructions(instructions: &[Instruction]) -> Program {
        let mut genome: u64 = 0;
        for (i, &instr) in instructions.iter().enumerate() {
            genome |= (instr.encode() as u64) << config::slot_offset(i);
        }
        Program { genome }
    }

    pub fn generate_random_program(rng: &mut impl Rng) -> Program {
        let instructions: Vec<Instruction> =
            (0..config::PROGRAM_LEN).map(|_| random_instruction(rng)).collect();
        Program::from_instructions(&instructions)
    }

    pub fn execute(&self, state: &[f32]) -> f32 {
        interpreter::run(&self.decode_instructions(), state)
    }

    /// Flip one random bit among the PROGRAM_LEN*INSTRUCTION_BITS meaningful bits.
    pub fn mutate(&mut self, rng: &mut impl Rng) {
        const MUTABLE_BITS: usize = config::PROGRAM_LEN * config::INSTRUCTION_BITS as usize;
        let bit = rng.random_range(0..MUTABLE_BITS);
        self.genome ^= 1u64 << bit;
    }
}

fn random_instruction(rng: &mut impl Rng) -> Instruction {
    let op = OpCode::from_bits(rng.random_range(0..config::NUM_OPCODES));
    let dst = rng.random_range(0..config::NUM_REGISTERS);
    Instruction::new(op, dst, random_operand(rng), random_operand(rng))
}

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