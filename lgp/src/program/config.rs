//! Configuration constants for the LGP system. Idea is to generalize instruction set
//! for future maintanance and expansion.
pub const NUM_OPCODES: u16 = 8;
pub const NUM_REGISTERS: usize = 4;
pub const NUM_INPUTS: usize = 4;

pub const INSTRUCTION_BITS: u32 = 11;
pub const OPCODE_BITS: u32 = 3;
pub const DST_BITS: u32 = 2;
pub const OPERAND_BITS: u32 = 3;
pub const OPERAND_INDEX_BITS: u32 = 2;

pub const PROGRAM_LEN: usize = 5;

//
pub const fn slot_offset(i: usize) -> u32 {
    (i as u32) * INSTRUCTION_BITS
}

// Check if constant put is valid
const _: () = assert!(PROGRAM_LEN as u32 * INSTRUCTION_BITS <= 64);
const _: () = assert!(OPCODE_BITS + DST_BITS + 2 * OPERAND_BITS == INSTRUCTION_BITS);
const _: () = assert!(OPERAND_BITS == OPERAND_INDEX_BITS + 1);
