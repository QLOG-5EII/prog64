// Configuration constants for the LGP system. Idea is to generalize instruction set
// for future maintanance and expansion.

// Number of supported instruction opcodes
pub const NUM_OPCODES: u16 = 8;
/// Number of registers available to instructions
pub const NUM_REGISTERS: usize = 4;
// Number of external inputs accessible to instructions
pub const NUM_INPUTS: usize = 4;

// Total number of bits used to encode one instruction
pub const INSTRUCTION_BITS: u32 = 11;

/// Number of bits reserved for the opcode field
pub const OPCODE_BITS: u32 = 3;

/// Number of bits reserved for the destination register
pub const DST_BITS: u32 = 2;

/// Number of bits used to encode each operand, including its type
pub const OPERAND_BITS: u32 = 3;

/// Number of bits used to encode an operand index
pub const OPERAND_INDEX_BITS: u32 = 2;

/// Maximum number of instructions in a program.
///
/// The complete genome must fit in a `u64`, so this is given by floor(64 / INSTRUCTION_BITS).
pub const PROGRAM_LEN: usize = 5;

/// Returns the starting bit position of instruction slot `i` in the genome
pub const fn slot_offset(i: usize) -> u32 {
    (i as u32) * INSTRUCTION_BITS
}

// Compile time check if constant values are valid
const _: () = assert!(PROGRAM_LEN as u32 * INSTRUCTION_BITS <= 64);
const _: () = assert!(OPCODE_BITS + DST_BITS + 2 * OPERAND_BITS == INSTRUCTION_BITS);
const _: () = assert!(OPERAND_BITS == OPERAND_INDEX_BITS + 1);
