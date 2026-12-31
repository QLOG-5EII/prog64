//! Instruction representation, encoding, decoding, and formatting for the LGP system.
//!
//! Each instruction is stored in 11 bits (modifiable in ./config.rs):
//! - 3 bits for the opcode.
//! - 2 bits for the destination register.
//! - 3 bits for each source operand.
use super::config::{DST_BITS, OPCODE_BITS, OPERAND_BITS, OPERAND_INDEX_BITS};
use std::fmt;

/// Creates a bit mask containing `bits` consecutive low-order bits
fn mask(bits: u32) -> u16 {
    ((1u32 << bits) - 1) as u16
}

/// Operation performed by an LGP instruction
///
/// Each variant has a fixed 3-bit representation, allowing eight
/// distinct operations to be encoded in the instruction genome
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpCode {
    Add = 0,
    Subtract = 1,
    Multiply = 2,
    Divide = 3,
    Ln = 4,
    Exp = 5,
    Max = 6,
    Min = 7,
}

/// Source of a value used by an instruction.
///
/// An operand can reference either an external environment input
/// or a value stored in a general-purpose register. The index is
/// encoded using `OPERAND_INDEX_BITS`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operand {
    /// Read a value from the environment input vector
    Input(usize),
    /// Read a value from one of the general-purpose registers
    Register(usize),
}

/// A single LGP instruction.
///
/// An instruction applies an operation to two source operands and
/// stores the result in the destination register.
///
/// Indices are encoded using the bit widths defined in `config`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Instruction {
    /// Operation performed by the instruction
    pub op: OpCode,
    /// Destination register receiving the result
    pub dst: usize,
    /// First source operand
    pub src1: Operand,
    /// Second source operand
    pub src2: Operand,
}

impl OpCode {
    /// All supported opcodes in their encoded order.
    ///
    /// The array index corresponds directly to the opcode's 3-bit value
    pub const ALL: [OpCode; 8] = [
        Self::Add,      // 0
        Self::Subtract, // 1
        Self::Multiply, // 2
        Self::Divide,   // 3
        Self::Ln,       // 4
        Self::Exp,      // 5
        Self::Max,      // 6
        Self::Min,      // 7
    ];

    /// Convert a 3-bit integer into the corresponding opcode
    pub fn from_bits(value: u16) -> Self {
        let index = (value & mask(OPCODE_BITS)) as usize; // always 0..=7
        Self::ALL[index]
    }

    /// Convert an opcode into its 3-bit integer representation
    pub fn to_bits(self) -> u8 {
        self as u8
    }

    /// Convert an opcode into its mnemonic string representation
    pub fn to_mnemonic(self) -> &'static str {
        match self {
            Self::Add => "ADD",
            Self::Subtract => "SUB",
            Self::Multiply => "MUL",
            Self::Divide => "DIV",
            Self::Ln => "LN",
            Self::Exp => "EXP",
            Self::Max => "MAX",
            Self::Min => "MIN",
        }
    }

    /// Convert a mnemonic string into the corresponding opcode
    pub fn from_mnemonic(s: &str) -> Option<Self> {
        Some(match s {
            "ADD" => Self::Add,
            "SUB" => Self::Subtract,
            "MUL" => Self::Multiply,
            "DIV" => Self::Divide,
            "LN" => Self::Ln,
            "EXP" => Self::Exp,
            "MAX" => Self::Max,
            "MIN" => Self::Min,
            _ => return None,
        })
    }
}

impl Instruction {
    /// Creates an instruction from its operation and operands
    pub fn new(op: OpCode, dst: usize, src1: Operand, src2: Operand) -> Self {
        Instruction {
            op,
            dst,
            src1,
            src2,
        }
    }

    /// Decodes an instruction from its raw bit representation.
    ///
    /// The raw bits are interpreted according to the layout defined in `config`.
    pub(crate) fn decode(raw: u16) -> Self {
        let opcode = OpCode::from_bits(raw & mask(OPCODE_BITS));
        let dst = ((raw >> OPCODE_BITS) & mask(DST_BITS)) as usize;
        let src1_bits = (raw >> (OPCODE_BITS + DST_BITS)) & mask(OPERAND_BITS);
        let src2_bits = (raw >> (OPCODE_BITS + DST_BITS + OPERAND_BITS)) & mask(OPERAND_BITS);

        Self {
            op: opcode,
            dst,
            src1: Self::decode_operand(src1_bits),
            src2: Self::decode_operand(src2_bits),
        }
    }

    /// Encodes the instruction into its raw bit representation.
    ///
    /// The bits are arranged according to the layout defined in `config`.
    pub fn encode(self) -> u16 {
        (self.op.to_bits() as u16)
            | ((self.dst as u16) << OPCODE_BITS)
            | (Self::encode_operand(self.src1) << (OPCODE_BITS + DST_BITS))
            | (Self::encode_operand(self.src2) << (OPCODE_BITS + DST_BITS + OPERAND_BITS))
    }

    /// Decodes an operand from its raw bit representation.
    fn decode_operand(bits: u16) -> Operand {
        let index = (bits & mask(OPERAND_INDEX_BITS)) as usize;
        if bits & (1 << OPERAND_INDEX_BITS) == 0 {
            Operand::Input(index)
        } else {
            Operand::Register(index)
        }
    }

    /// Encodes an operand into its raw bit representation.
    fn encode_operand(op: Operand) -> u16 {
        match op {
            Operand::Input(i) => (i as u16) & mask(OPERAND_INDEX_BITS),
            Operand::Register(i) => {
                ((i as u16) & mask(OPERAND_INDEX_BITS)) | (1 << OPERAND_INDEX_BITS)
            }
        }
    }
}

/// Implement Display for Instruction
impl fmt::Display for OpCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_mnemonic())
    }
}

/// Implement Display for Operand
impl fmt::Display for Operand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Operand::Input(i) => write!(f, "in[{i}]"),
            Operand::Register(r) => write!(f, "r{r}"),
        }
    }
}

/// Implement Display for Instruction
impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "r{} = {}({}, {})",
            self.dst, self.op, self.src1, self.src2
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Raw bits: Test that encoding and decoding an instruction returns the original instruction
    #[test]
    fn opcode_bits_roundtrip() {
        for bits in 0u16..8 {
            assert_eq!(OpCode::from_bits(bits).to_bits() as u16, bits);
        }
    }

    /// Mnemonic: Test that encoding and decoding an instruction returns the original instruction
    #[test]
    fn opcode_mnemonic_roundtrip() {
        for bits in 0u16..8 {
            let op = OpCode::from_bits(bits);
            assert_eq!(OpCode::from_mnemonic(op.to_mnemonic()), Some(op));
        }
    }

    /// Instruction: Test that encoding and decoding an instruction returns the original instruction
    #[test]
    fn instruction_roundtrip() {
        let instr = Instruction::new(OpCode::Max, 2, Operand::Input(1), Operand::Register(3));
        assert_eq!(Instruction::decode(instr.encode()), instr);
    }

    /// Operand: Test that encoding and decoding an operand returns the original operand
    /// Bit 0-2 are opcode (LSB)
    #[test]
    fn lut_matches_enum() {
        for (i, op) in OpCode::ALL.iter().enumerate() {
            assert_eq!(op.to_bits() as usize, i);
        }
    }

    #[test]
    fn unknown_mnemonic_is_none() {
        assert_eq!(OpCode::from_mnemonic("MOM"), None);
    }

    /// Test display
    #[test]
    fn display_instruction() {
        let instr = Instruction::new(OpCode::Add, 0, Operand::Input(0), Operand::Register(1));
        assert_eq!(format!("{}", instr), "r0 = ADD(in[0], r1)");
    }
}
