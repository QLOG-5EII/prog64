//! Instruction representation and manipulation

use super::config::{DST_BITS, OPCODE_BITS, OPERAND_BITS, OPERAND_INDEX_BITS};
use std::fmt;

/*
Make a mask of `bits` bit
ie. bits = 3 ==> Ob111
*/
fn mask(bits: u32) -> u16 {
    ((1u32 << bits) - 1) as u16
}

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operand {
    Input(usize),
    Register(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Instruction {
    pub op: OpCode,
    pub dst: usize,
    pub src1: Operand,
    pub src2: Operand,
}

impl OpCode {
    /// Every opcode, adressed in LUT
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

    pub fn from_bits(value: u16) -> Self {
        let index = (value & mask(OPCODE_BITS)) as usize; // always 0..=7
        Self::ALL[index]
    }

    pub fn to_bits(self) -> u8 {
        self as u8
    }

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
    pub fn new(op: OpCode, dst: usize, src1: Operand, src2: Operand) -> Self {
        Instruction {
            op,
            dst,
            src1,
            src2,
        }
    }

    // generic decode, visible to the whole crate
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

    pub fn encode(self) -> u16 {
        (self.op.to_bits() as u16)
            | ((self.dst as u16) << OPCODE_BITS)
            | (Self::encode_operand(self.src1) << (OPCODE_BITS + DST_BITS))
            | (Self::encode_operand(self.src2) << (OPCODE_BITS + DST_BITS + OPERAND_BITS))
    }

    fn decode_operand(bits: u16) -> Operand {
        let index = (bits & mask(OPERAND_INDEX_BITS)) as usize;
        if bits & (1 << OPERAND_INDEX_BITS) == 0 {
            Operand::Input(index)
        } else {
            Operand::Register(index)
        }
    }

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

impl fmt::Display for Operand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Operand::Input(i) => write!(f, "in[{i}]"),
            Operand::Register(r) => write!(f, "r{r}"),
        }
    }
}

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
