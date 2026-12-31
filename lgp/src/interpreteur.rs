use crate::instruction::{Input, Instruction, Opcode, Operand, Register};

pub const INSTRUCTION_SIZE: usize = 11;  // number of bits used to encode an instruction
pub const NB_INSTRUCTION: usize = 5;     // number of instructions per program


/// Decodes an operand from its binary form
///
/// The most-significant bit (MSB) determines the operation type:
/// - `0`: operand is an input
/// - `1`: operand is a register
/// 
/// # Parameters
///
/// - `operand_bits`: operand bitstring
/// - `mutation_rate`: mutation (bit-flipping) probability
/// - `rng`: random number generator
///
/// # Return value
///
/// An `Operand` corresponding to either an input or a register
fn decode_operand(operand_bits: u8) -> Operand {
    if operand_bits & 0b100 == 0 {
        Operand::Input(Input::choose_input(operand_bits & 0b011))
    } else {
        Operand::Register(Register::choose_register(operand_bits & 0b011))
    }
}


/// Decodes an 11-bit instruction
/// 
/// An instruction is layed out in the following manner:
/// - **OPCODE**: 3 bits
/// - **DESTINATION REGISTER**: 2 bits
/// - **FIRST OPERAND**: 3 bits
/// - **SECOND OPERAND**: 3 bits
/// 
/// # Parameters
///
/// - `inst_bits`: instruction bitstring
///
/// # Return value
/// 
/// An `Instruction` struct with the instruction operator,
/// destination registers and both operands
fn decode_instruction_11b(inst_bits: u16) -> Instruction {
    // instruction format: 000 00 000 000 | X XXXX (unused)
    
    // opcode
    let instruction_bits = inst_bits;
    let bit_opcode = ((instruction_bits & 0b11100000000) >> 8) as u8;
    let opcode = Opcode::choose_opcode(bit_opcode);

    // destination register
    let bit_destination = ((instruction_bits & 0b00011000000) >> 6) as u8;
    let destination = Register::choose_register(bit_destination);

    // first operand
    let bit_operande1 = ((instruction_bits & 0b00000111000) >> 3) as u8;
    let op1 = decode_operand(bit_operande1);

    // second operand
    let bit_operande2 = (instruction_bits & 0b00000000111) as u8;
    let op2 = decode_operand(bit_operande2);

    let instruction = Instruction {
        opcode,
        output: destination,
        operande1: op1,
        operande2: op2,
    };

    instruction
}


/// Decodes a 64-bit program
/// 
/// # Parameters
///
/// - `programme`: program bitstring
///
/// # Return value
/// 
/// A `Vec<Instruction>` vector with `NB_INSTRUCTION`
/// `Instruction` structs
pub fn decode_instruction_64b(programme: u64) -> Vec<Instruction> {
    let mut instructions = Vec::new();

    for i in 0..NB_INSTRUCTION {
        let shift = i * INSTRUCTION_SIZE;
        let instruction_actuel = ((programme >> shift) & 0x7FF) as u16;
        instructions.push(decode_instruction_11b(instruction_actuel));
    }
    instructions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_operand() {
        assert_eq!(decode_operand(0b000), Operand::Input(Input::I0));
        assert_eq!(decode_operand(0b001), Operand::Input(Input::I1));
        assert_eq!(decode_operand(0b010), Operand::Input(Input::I2));
        assert_eq!(decode_operand(0b011), Operand::Input(Input::I3));

        assert_eq!(decode_operand(0), Operand::Input(Input::I0));
        assert_eq!(decode_operand(1), Operand::Input(Input::I1));
        assert_eq!(decode_operand(2), Operand::Input(Input::I2));
        assert_eq!(decode_operand(3), Operand::Input(Input::I3));

        assert_eq!(decode_operand(0b100), Operand::Register(Register::R0));
        assert_eq!(decode_operand(0b101), Operand::Register(Register::R1));
        assert_eq!(decode_operand(0b110), Operand::Register(Register::R2));
        assert_eq!(decode_operand(0b111), Operand::Register(Register::R3));

        assert_eq!(decode_operand(4), Operand::Register(Register::R0));
        assert_eq!(decode_operand(5), Operand::Register(Register::R1));
        assert_eq!(decode_operand(6), Operand::Register(Register::R2));
        assert_eq!(decode_operand(7), Operand::Register(Register::R3));
    }

    #[test]
    fn test_decode_instruction() {
        let bits1: u16 = 0b00001100011; // R1 = add(R0, I3)
        let instruction1 = decode_instruction_11b(bits1);

        assert_eq!(instruction1.opcode, Opcode::Add);
        assert_eq!(instruction1.output, Register::R1);
        assert_eq!(instruction1.operande1, Operand::Register(Register::R0));
        assert_eq!(instruction1.operande2, Operand::Input(Input::I3));

        let bits2: u16 = 0b10011101110; // R3 = ln(R1, R2)
        let instruction2 = decode_instruction_11b(bits2);

        assert_eq!(instruction2.opcode, Opcode::Ln);
        assert_eq!(instruction2.output, Register::R3);
        assert_eq!(instruction2.operande1, Operand::Register(Register::R1));
        assert_eq!(instruction2.operande2, Operand::Register(Register::R2));
    }
    #[test]
    fn test_decode_instruction_64b() {
        // 011 01 001 111  -->  R1 = div(I1, R3)
        let bits: u64 = 0b1100110010000110001110011101110101100010100100000011001101001111;
        // R1 = add(R0, I3), R3 = ln(R1, R2), R2 = exp(I1, I2), R0 = mul(I0, R2) , R1 = div(I1, R3)

        let instructions = decode_instruction_64b(bits);

        // R1 = add(R0, I3)
        assert_eq!(instructions[4].opcode, Opcode::Add);
        assert_eq!(instructions[4].output, Register::R1);
        assert_eq!(instructions[4].operande1, Operand::Register(Register::R0));
        assert_eq!(instructions[4].operande2, Operand::Input(Input::I3));

        // R3 = ln(R1, R2)
        assert_eq!(instructions[3].opcode, Opcode::Ln);
        assert_eq!(instructions[3].output, Register::R3);
        assert_eq!(instructions[3].operande1, Operand::Register(Register::R1));
        assert_eq!(instructions[3].operande2, Operand::Register(Register::R2));

        //R2 = exp(I1, I2)
        assert_eq!(instructions[2].opcode, Opcode::Exp);
        assert_eq!(instructions[2].output, Register::R2);
        assert_eq!(instructions[2].operande1, Operand::Input(Input::I1));
        assert_eq!(instructions[2].operande2, Operand::Input(Input::I2));

        //R0 = mul(I0, R2)
        assert_eq!(instructions[1].opcode, Opcode::Mul);
        assert_eq!(instructions[1].output, Register::R0);
        assert_eq!(instructions[1].operande1, Operand::Input(Input::I0));
        assert_eq!(instructions[1].operande2, Operand::Register(Register::R2));

        //R1 = div(I1, R3)
        assert_eq!(instructions[0].opcode, Opcode::Div);
        assert_eq!(instructions[0].output, Register::R1);
        assert_eq!(instructions[0].operande1, Operand::Input(Input::I1));
        assert_eq!(instructions[0].operande2, Operand::Register(Register::R3));
    }
}
