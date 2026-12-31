use crate::instruction::{Input, Instruction, Opcode, Operand, Register};
use crate::interpreteur::{NB_INSTRUCTION, decode_instruction_64b};


/// Extracts the numerical value of an operand (either a register or an input)
///
/// # Parameters
///
/// - `operand`: operand
/// - `registre`: array of 4 registers
/// - `inputs`: array of 4 input values
///
/// # Return value
///
/// The numerical value of the input operand
fn get_operand(operand: Operand, registre: &[f32; 4], inputs: &[f32; 4]) -> f32 {
    // operand index is used to access its value in the corresponding array
    match operand {
        Operand::Register(reg) => registre[reg.index_registre()],
        Operand::Input(input) => inputs[input.index_input()]
    }
}


/// Executes a full program
/// 
/// Every instruction in the program is decoded and executed, its final
/// results is stored in an array
/// 
/// **Available operations:**
/// - Addition
/// - Subtraction
/// - Multiplication
/// - Division
/// - Natural logarithm
/// - Exponential
/// - Maximum
/// - Minimum
///
/// # Parameters
///
/// - `instructions`: vector of `Instruction` structs to be individually executed
/// - `registre`: array of 4 initialized registers
/// - `inputs`: array of 4 input values
///
/// # Return value
///
/// An array of the instruction results
pub fn execute_programme_64b(instructions: &Vec<Instruction>, registre: &mut [f32; 4], inputs: &[f32; 4]) -> [f32; 4] {
    let mut result: f32;

    for i in 0..NB_INSTRUCTION {
        let a = get_operand(instructions[i].operande1, registre, inputs);
        let b = get_operand(instructions[i].operande2, registre, inputs);
        let index_ouput = instructions[i].output.index_registre();

        result = match instructions[i].opcode {
            Opcode::Add => a + b,
            Opcode::Sub => a - b,
            Opcode::Mul => a * b,
            Opcode::Div => a / (b + 1e-12),
            Opcode::Ln => (a.abs() + 1e-12).ln(),
            Opcode::Exp => a.exp(),
            Opcode::Max => a.max(b),
            Opcode::Min => a.min(b),
        };
        registre[index_ouput] = result;
    }
    let output = registre.clone();
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    // checks if the operand numerical value is correctly retrieved
    fn test_get_operand() {
        let registre: [f32; 4] = [12.0, 16.5, 8.02, 13.9];
        let inputs: [f32; 4] = [9.8, 12.5, 53.0, 11.2];

        let op1 = Operand::Register(Register::R0);
        let op2 = Operand::Register(Register::R2);
        let op3 = Operand::Input(Input::I1);
        let op4 = Operand::Input(Input::I3);

        assert_eq!(get_operand(op1, &registre, &inputs), 12.0);
        assert_eq!(get_operand(op2, &registre, &inputs), 8.02);
        assert_eq!(get_operand(op3, &registre, &inputs), 12.5);
        assert_eq!(get_operand(op4, &registre, &inputs), 11.2);
    }

    #[test]
    // executes a whole program and checks its results
    fn test_execute_programme_64b() {
        // 011 01 001 111  -->  R1 = div(I1, R3)
        let bits: u64 = 0b1100110010000110001110011101110101100010100100000011001101001111;
        // R1 = add(R0, I3), R3 = ln(R1, R2), R2 = exp(I1, I2), R0 = mul(I0, R2) , R1 = div(I1, R3)
        
        let mut registre = [12.0, 16.5, 8.02, 13.9];

        let inputs: [f32; 4] = [9.8, 12.5, 53.0, 11.2];

        let r1 = inputs[1] / registre[3];      // R1 = div(I1, R3)
        let r0 = inputs[0] * registre[2];      // R0 = mul(I0, R2)
        let r2 = inputs[1].exp();              // R2 = exp(I1, I2)
        let r3 = r1.ln();                      // R3 = ln(R1, R2)
        let r1_ = r0 + inputs[3];              // R1 = add(R0, I3)

        let instructions = decode_instruction_64b(bits);
        let result: [f32; 4] = execute_programme_64b(&instructions, &mut registre, &inputs);

        assert_eq!(result[0], r0);
        assert_eq!(result[1], r1_);
        assert_eq!(result[2], r2);
        assert_eq!(result[3], r3);
    }
}
