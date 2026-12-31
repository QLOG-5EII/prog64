//! Representation, encoding, execution, mutation, and serialization
//! of linear genetic programs.

use rand::{Rng, RngExt};
use std::fmt;

use super::config;
use super::instruction::{Instruction, OpCode, Operand};
use super::interpreter;
use serde::{Deserialize, Serialize};
use std::{
    fs::File,
    io::{BufReader, BufWriter, Write},
    path::Path,
};

/// Represents a variable-length linear genetic program.
///
/// Instructions are encoded in a single `u64` genome, with each
/// instruction occupying [`config::INSTRUCTION_BITS`] bits.
/// The number of active instructions is stored in `len`.
///
/// The first instruction occupies the least significant bits.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct Program {
    genome: u64,
    len: usize,
}

/// Methods for creating, manipulating, executing, and saving programs
impl Program {
    /// Create a new Program with the given genome and length.
    /// The length is clamped to [1, PROGRAM_LEN] and the genome is masked to keep only the active bits.
    /// # Example:
    /// let program = Program::from_genome(0b101, 2);
    /// # Arguments
    /// * `genome` - The u64 representation of the program's instructions.
    /// * `len` - The length of the program
    pub fn from_genome(genome: u64, len: usize) -> Program {
        // Clamp len to be within [1, PROGRAM_LEN]
        let len = len.clamp(1, config::PROGRAM_LEN);

        // Create a new Program with the given genome and length.
        let mut prog = Program { genome, len: 0 };
        prog.set_len(len);
        prog
    }

    /// Sets the program length, clamped to `1..=PROGRAM_LEN`.
    ///
    /// Bits belonging to instructions beyond the new length are cleared.
    pub fn set_len(&mut self, len: usize) {
        let len = len.clamp(1, config::PROGRAM_LEN);

        // Clear the bits beyond the new length
        let active_bits = (len * config::INSTRUCTION_BITS as usize) as u32;
        let active_mask = (1u64 << active_bits) - 1;
        self.genome &= active_mask;
        self.len = len;
    }

    /// Returns the number of bits occupied by active instructions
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

    /// /// Returns whether the program contains no instructions.
    ///
    /// Valid programs always contain at least one instruction.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Decodes the active genome bits into instructions.
    ///
    /// Instructions are returned in execution order, starting with
    /// the instruction stored in the least significant bits.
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

    /// Encodes a slice of instructions into a program.
    ///
    /// The first instruction is stored in the least significant bits.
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

    /// Generates a random program with a random valid length
    /// and randomly generated instructions.
    ///
    /// # Arguments
    /// * `rng` - Random number generator.
    pub fn generate_random_program(rng: &mut impl Rng) -> Program {
        let len = rng.random_range(1..=config::PROGRAM_LEN);
        let instructions: Vec<Instruction> = (0..len).map(|_| random_instruction(rng)).collect();
        Program::from_instructions(&instructions)
    }

    /// Executes the program on the provided input state.
    ///
    /// Returns the value of register 0 after execution.
    ///
    /// # Arguments
    /// * `state` - Input values available to the program.
    pub fn execute(&self, state: &[f32]) -> f32 {
        interpreter::run(&self.decode_instructions(), state)
    }

    /// Flips one randomly selected bit among the active genome bits.
    ///
    /// The program length remains unchanged.
    ///
    /// # Arguments
    /// * `rng` - Random number generator.
    pub fn mutate(&mut self, rng: &mut impl Rng) {
        let mutable_bits = self.active_bits();
        if mutable_bits == 0 {
            return;
        }
        let bit = rng.random_range(0..mutable_bits);
        self.genome ^= 1u64 << bit;
    }

    /// Independently flips each active genome bit with probability `p`.
    ///
    /// The program length remains unchanged.
    ///
    /// # Arguments
    /// * `rng` - Random number generator.
    /// * `p` - Probability of flipping each bit, in the range `[0, 1]`.
    pub fn mutate_with_rate(&mut self, rng: &mut impl Rng, p: f32) {
        let mutable_bits: usize = self.len * config::INSTRUCTION_BITS as usize;
        for bit in 0..mutable_bits {
            if rng.random_bool(p as f64) {
                self.genome ^= 1u64 << bit;
            }
        }
    }

    /// Randomly increases or decreases the program length by one.
    ///
    /// The length is kept within `1..=PROGRAM_LEN`. When increasing,
    /// a new random instruction is appended; when decreasing,
    /// the last instruction is removed.
    ///
    /// # Arguments
    /// * `rng` - Random number generator.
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

    /// Saves the program as a JSON file.
    ///
    /// The serialized data contains the genome and instruction count.
    ///
    /// # Errors
    /// Returns an error if the file cannot be created or serialization fails.
    /// # Example:
    /// best_program.save("best_cartpole.json")?;
    pub fn save<P: AsRef<Path>>(&self, path: P) -> Result<(), Box<dyn std::error::Error>> {
        let file = File::create(path)?;
        let writer = BufWriter::new(file);

        serde_json::to_writer_pretty(writer, self)?;

        Ok(())
    }

    /// Load a program from a JSON file, returning a Program instance.
    ///
    /// The program length is validated during deserialization.
    ///
    /// # Example:
    /// let best_program = Program::load("best_cartpole.json")?;
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self, Box<dyn std::error::Error>> {
        let file = File::open(path)?;
        let reader = BufReader::new(file);

        let program: Self = serde_json::from_reader(reader)?;

        Ok(program)
    }

    /// Saves the program in a human-readable text format.
    ///
    /// The output includes the genome, program length, and decoded instructions.
    ///
    /// # Errors
    /// Returns an error if the file cannot be created or written.
    pub fn save_readable<P: AsRef<Path>>(&self, path: P) -> Result<(), Box<dyn std::error::Error>> {
        let file = File::create(path)?;
        let mut writer = BufWriter::new(file);

        writeln!(writer, "# Linear Genetic Program")?;
        writeln!(writer, "# Genome: {:#066b}", self.genome)?;
        writeln!(writer, "# Length: {}", self.len)?;
        writeln!(writer)?;

        write!(writer, "{}", self)?;

        Ok(())
    }
}

/// Custom deserialization for Program to ensure that the length is valid and the genome is consistent with the length
impl<'de> Deserialize<'de> for Program {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct ProgramData {
            genome: u64,
            len: usize,
        }

        let data = ProgramData::deserialize(deserializer)?;

        if data.len == 0 || data.len > config::PROGRAM_LEN {
            return Err(serde::de::Error::custom("Invalid program length"));
        }

        // Reuse the constructor to maintain the program invariant.
        Ok(Program::from_genome(data.genome, data.len))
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

/// Generate a random instruction with random opcode, destination register, and operands
fn random_instruction(rng: &mut impl Rng) -> Instruction {
    let op = OpCode::from_bits(rng.random_range(0..config::NUM_OPCODES));
    let dst = rng.random_range(0..config::NUM_REGISTERS);
    Instruction::new(op, dst, random_operand(rng), random_operand(rng))
}

/// Randomly choose an operand, either an input or a register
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
    use crate::program::config::{INSTRUCTION_BITS, PROGRAM_LEN};
    use env::pcgrng::PCGRng;

    struct FailOnWrite {
        writes: usize,
        fail_at: usize,
    }

    impl fmt::Write for FailOnWrite {
        fn write_str(&mut self, _: &str) -> fmt::Result {
            self.writes += 1;

            if self.writes == self.fail_at {
                Err(fmt::Error)
            } else {
                Ok(())
            }
        }
    }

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

    // ---------- helpers ----------

    /// Mask of the active bits for a program of length `len`
    fn active_mask(len: usize) -> u64 {
        let bits = len as u32 * INSTRUCTION_BITS;
        if bits >= 64 {
            u64::MAX
        } else {
            (1u64 << bits) - 1
        }
    }

    fn sample_instructions() -> Vec<Instruction> {
        vec![
            Instruction::new(OpCode::Add, 0, Operand::Input(2), Operand::Input(3)),
            Instruction::new(OpCode::Max, 2, Operand::Input(1), Operand::Register(3)),
            Instruction::new(OpCode::Ln, 1, Operand::Register(0), Operand::Input(0)),
        ]
    }

    // ---------- from_genome / set_len / getters ----------

    #[test]
    fn from_genome_keeps_genome_and_len() {
        let p = Program::from_genome(0b101, 2);
        assert_eq!(p.genome(), 0b101);
        assert_eq!(p.len(), 2);
        assert!(!p.is_empty());
    }

    #[test]
    fn from_genome_clamps_len() {
        assert_eq!(Program::from_genome(0, 0).len(), 1);
        assert_eq!(Program::from_genome(0, 99).len(), PROGRAM_LEN);
    }

    #[test]
    fn from_genome_clears_inactive_bits() {
        for len in 1..=PROGRAM_LEN {
            let p = Program::from_genome(u64::MAX, len);
            assert_eq!(p.genome(), active_mask(len));
        }
    }

    #[test]
    fn set_len_shrink_clears_dropped_slots() {
        let mut p = Program::from_genome(u64::MAX, PROGRAM_LEN);
        p.set_len(2);
        assert_eq!(p.len(), 2);
        assert_eq!(p.genome(), active_mask(2));
    }

    #[test]
    fn set_len_clamps() {
        let mut p = Program::from_genome(0, 3);
        p.set_len(0);
        assert_eq!(p.len(), 1);
        p.set_len(100);
        assert_eq!(p.len(), PROGRAM_LEN);
    }

    #[test]
    fn active_bits_is_len_times_instruction_bits() {
        for len in 1..=PROGRAM_LEN {
            let p = Program::from_genome(0, len);
            assert_eq!(p.active_bits(), len * INSTRUCTION_BITS as usize);
        }
    }

    // ---------- from_instructions / decode_instructions ----------

    #[test]
    fn instructions_roundtrip() {
        let instrs = sample_instructions();
        let p = Program::from_instructions(&instrs);
        assert_eq!(p.len(), instrs.len());
        assert_eq!(p.decode_instructions(), instrs);
    }

    #[test]
    fn first_instruction_is_in_lowest_bits() {
        let instrs = sample_instructions();
        let p = Program::from_instructions(&instrs);
        let slot0 = (p.genome() & ((1 << INSTRUCTION_BITS) - 1)) as u16;
        assert_eq!(slot0, instrs[0].encode());
    }

    // ---------- execute ----------

    #[test]
    fn execute_returns_r0() {
        // r0 = in[2] + in[3]
        let p = Program::from_instructions(&sample_instructions()[..1]);
        assert_eq!(p.execute(&[0.0, 0.0, 0.25, 0.5]), 0.75);
    }

    // ---------- generate_random_program ----------

    #[test]
    fn random_program_is_valid() {
        let mut rng = PCGRng::seed(1);
        let mut lens_seen = [false; PROGRAM_LEN + 1];
        for _ in 0..1_000 {
            let p = Program::generate_random_program(&mut rng);
            assert!((1..=PROGRAM_LEN).contains(&p.len()));
            assert_eq!(p.genome() & !active_mask(p.len()), 0);
            for instr in p.decode_instructions() {
                assert!(instr.dst < config::NUM_REGISTERS);
            }
            lens_seen[p.len()] = true;
        }
        assert!(lens_seen[1..].iter().all(|&s| s));
    }

    #[test]
    fn random_operands_cover_inputs_and_registers() {
        let mut rng = PCGRng::seed(2);
        let (mut inputs, mut regs) = (0, 0);

        for _ in 0..1_000 {
            match random_operand(&mut rng) {
                Operand::Input(i) => {
                    assert!(i < config::NUM_INPUTS);
                    inputs += 1;
                }
                Operand::Register(r) => {
                    assert!(r < config::NUM_REGISTERS);
                    regs += 1;
                }
            }
        }

        assert!(inputs > 400, "Not enough inputs generated: {inputs}");
        assert!(regs > 400, "Not enough registers generated: {regs}");
    }

    // ---------- mutate ----------

    #[test]
    fn mutate_flips_one_active_bit() {
        let mut rng = PCGRng::seed(3);
        for len in 1..=PROGRAM_LEN {
            let parent = Program::from_genome(0x0123_4567_89AB_CDEF, len);
            for _ in 0..200 {
                let mut child = parent;
                child.mutate(&mut rng);
                let diff = parent.genome() ^ child.genome();
                assert_eq!(diff.count_ones(), 1);
                assert_eq!(diff & !active_mask(len), 0);
                assert_eq!(child.len(), len);
            }
        }
    }

    // ---------- mutate_with_rate ----------

    #[test]
    fn mutate_with_rate_zero() {
        let mut rng = PCGRng::seed(4);
        let parent = Program::from_genome(0xABCD, 3);
        let mut child = parent;
        child.mutate_with_rate(&mut rng, 0.0);
        assert_eq!(child.genome(), parent.genome());
    }

    #[test]
    fn mutate_with_rate_one_flips_only_active_bits() {
        let mut rng = PCGRng::seed(5);
        for len in 1..=PROGRAM_LEN {
            let parent = Program::from_genome(0, len);
            let mut child = parent;
            child.mutate_with_rate(&mut rng, 1.0);
            assert_eq!(child.genome(), active_mask(len));
        }
    }

    // ---------- mutate_length ----------

    #[test]
    fn mutate_length_changes_by_one_and_keeps_prefix() {
        let mut rng = PCGRng::seed(6);
        for len in 1..=PROGRAM_LEN {
            let parent = Program::from_genome(0x0123_4567_89AB_CDEF, len);
            for _ in 0..100 {
                let mut child = parent;
                child.mutate_length(&mut rng);

                let d = child.len() as isize - parent.len() as isize;
                assert!(d.abs() <= 1);
                assert!((1..=PROGRAM_LEN).contains(&child.len()));
                assert_eq!(child.genome() & !active_mask(child.len()), 0);

                let n = parent.len().min(child.len());
                assert_eq!(
                    parent.decode_instructions()[..n],
                    child.decode_instructions()[..n]
                );
            }
        }
    }

    #[test]
    fn mutate_length_respects_bounds() {
        let mut rng = PCGRng::seed(7);
        for _ in 0..100 {
            let mut short = Program::from_genome(0, 1);
            short.mutate_length(&mut rng);
            assert!(short.len() <= 2);

            let mut long = Program::from_genome(0, PROGRAM_LEN);
            long.mutate_length(&mut rng);
            assert!(long.len() >= PROGRAM_LEN - 1);
        }
    }

    #[test]
    fn mutate_length_both_directions_happen() {
        let mut rng = PCGRng::seed(8);
        let (mut up, mut down) = (false, false);
        for _ in 0..100 {
            let mut p = Program::from_genome(0, 3);
            p.mutate_length(&mut rng);
            up |= p.len() == 4;
            down |= p.len() == 2;
        }
        assert!(up && down);
    }

    // ---------- Display ----------

    #[test]
    fn display_program() {
        let p = Program::from_instructions(&sample_instructions()[..2]);
        let expected = format!(
            "Program (length: 2):\n  0: r0 = ADD(in[2], in[3])\n  1: r2 = MAX(in[1], r3)\n  Raw genome: {:#066b}\n",
            p.genome()
        );
        assert_eq!(p.to_string(), expected);
    }

    #[test]
    fn set_len_keeps_only_active_bits() {
        let mut p = Program {
            genome: u64::MAX,
            len: 1,
        };

        p.set_len(PROGRAM_LEN);

        let active_bits = PROGRAM_LEN * INSTRUCTION_BITS as usize;
        let expected_mask = (1u64 << active_bits) - 1;

        assert_eq!(p.len(), PROGRAM_LEN);
        assert_eq!(p.genome(), expected_mask);
    }

    #[test]
    fn mutate_dont_do_when_program_has_zero_length() {
        let mut rng = PCGRng::seed(9);

        let mut p = Program {
            genome: 0x1234_5678,
            len: 0,
        };

        let original_genome = p.genome();

        p.mutate(&mut rng);

        assert_eq!(p.genome(), original_genome);
        assert_eq!(p.len(), 0);
    }

    #[test]
    fn mask_full_width() {
        let bits_per_instruction = INSTRUCTION_BITS as usize;

        // Find the smallest length that covers at least 64 bits.
        let len = (64 + bits_per_instruction - 1) / bits_per_instruction;

        assert_eq!(active_mask(len), u64::MAX);
    }

    #[test]
    fn display_format_errors() {
        use std::fmt::Write;

        let p = Program::from_instructions(&sample_instructions());

        for fail_at in 1..100 {
            let mut writer = FailOnWrite { writes: 0, fail_at };

            let _ = write!(&mut writer, "{}", p);
        }
    }
    #[test]
    fn save_readable_test() {
        let instructions = sample_instructions();
        let program = Program::from_instructions(&instructions);

        let path = std::env::temp_dir().join("test_program.lgp");

        program.save_readable(&path).unwrap();

        let content = std::fs::read_to_string(&path).unwrap();

        assert!(content.contains("# Linear Genetic Program"));
        assert!(content.contains("# Genome:"));
        assert!(content.contains("# Length:"));
        assert!(content.contains("r0 = ADD(in[2], in[3])"));

        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn save_and_load_roundtrip() {
        let instructions = sample_instructions();
        let original = Program::from_instructions(&instructions);

        let path = std::env::temp_dir().join(format!(
            "test_program_roundtrip_{}.json",
            std::process::id()
        ));

        original.save(&path).unwrap();

        let loaded = Program::load(&path).unwrap();

        assert_eq!(loaded, original);
        assert_eq!(loaded.genome(), original.genome());
        assert_eq!(loaded.len(), original.len());

        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn save_fails_with_invalid_path() {
        let program = Program::from_genome(0x1234, 2);

        let path = std::env::temp_dir()
            .join("nonexistent_directory")
            .join("program.json");

        let result = program.save(&path);

        assert!(result.is_err());
    }

    #[test]
    fn load_fails_when_file_does_not_exist() {
        let path =
            std::env::temp_dir().join(format!("nonexistent_program_{}.json", std::process::id()));

        let _ = std::fs::remove_file(&path);

        let result = Program::load(&path);

        assert!(result.is_err());
    }

    #[test]
    fn load_fails_with_invalid_json() {
        let path =
            std::env::temp_dir().join(format!("invalid_program_{}.json", std::process::id()));

        std::fs::write(&path, "this is not valid JSON").unwrap();

        let result = Program::load(&path);

        assert!(result.is_err());

        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn load_fails_with_invalid_program_length() {
        let path = std::env::temp_dir().join(format!(
            "invalid_length_program_{}.json",
            std::process::id()
        ));

        let invalid_json = format!(r#"{{"genome": 123, "len": {}}}"#, PROGRAM_LEN + 1);

        std::fs::write(&path, invalid_json).unwrap();

        let result = Program::load(&path);

        assert!(result.is_err());

        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn load_fails_with_zero_program_length() {
        let path =
            std::env::temp_dir().join(format!("zero_length_program_{}.json", std::process::id()));

        std::fs::write(&path, r#"{"genome": 123, "len": 0}"#).unwrap();

        let result = Program::load(&path);

        assert!(result.is_err());

        std::fs::remove_file(path).unwrap();
    }
}
