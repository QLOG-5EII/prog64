//! Executes linear genetic programs using input values and registers.
//!
//! Instructions are evaluated sequentially. Each instruction reads its
//! operands, applies an operation, and stores the result in a destination
//! register. The final output is the value of register 0.
use super::config::NUM_REGISTERS;
use super::instruction::{Instruction, OpCode, Operand};

/// Executes a sequence of instructions on the provided input.
///
/// All registers are initialized to `0.0`. Instructions are executed
/// sequentially, and the final value of register 0 is returned.
///
/// Division by values close to zero and logarithms of non-positive
/// values return `0.0`.
///
/// # Arguments
/// * `instructions` - Instructions to execute, in execution order.
/// * `input` - Input values accessible to the instructions.
///
/// # Returns
/// The final value stored in register 0.
pub fn run(instructions: &[Instruction], input: &[f32]) -> f32 {
    let mut registers = [0.0f32; NUM_REGISTERS];
    for &instruction in instructions {
        execute_instruction(instruction, input, &mut registers);
    }
    registers[0]
}

/// Reads the value of an operand from the input or register array.
///
/// # Arguments
/// * `operand` - Operand specifying an input or register index.
/// * `input` - Input values.
/// * `registers` - Current register values.
///
/// # Returns
/// The value referenced by the operand.
fn read_operand(operand: Operand, input: &[f32], registers: &[f32; NUM_REGISTERS]) -> f32 {
    match operand {
        Operand::Input(i) => input[i],
        Operand::Register(i) => registers[i],
    }
}

/// Executes one instruction and stores its result in the destination register.
///
/// The operation is applied to the two source operands. Division by a
/// near-zero value and logarithms of non-positive values return `0.0`.
///
/// # Arguments
/// * `instruction` - Instruction to execute.
/// * `input` - Input values accessible to the instruction.
/// * `registers` - Mutable register array used to read operands and store the result.
fn execute_instruction(
    instruction: Instruction,
    input: &[f32],
    registers: &mut [f32; NUM_REGISTERS],
) {
    let a = read_operand(instruction.src1, input, registers);
    let b = read_operand(instruction.src2, input, registers);

    let result = match instruction.op {
        OpCode::Add => a + b,
        OpCode::Subtract => a - b,
        OpCode::Multiply => a * b,
        OpCode::Divide => {
            if b.abs() < 1e-9 {
                0.0
            } else {
                a / b
            }
        }
        OpCode::Ln => {
            if a > 0.0 {
                a.ln()
            } else {
                0.0
            }
        }
        OpCode::Exp => a.exp(),
        OpCode::Max => a.max(b),
        OpCode::Min => a.min(b),
    };

    registers[instruction.dst] = result;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_then_sub() {
        let program = [
            Instruction::new(OpCode::Add, 0, Operand::Input(0), Operand::Input(1)),
            Instruction::new(OpCode::Subtract, 1, Operand::Input(2), Operand::Input(3)),
        ];
        assert_eq!(run(&program, &[1.0, 2.0, 3.0, 4.0]), 3.0);
    }

    #[test]
    fn divide_by_zero_is_zero() {
        let program = [Instruction::new(
            OpCode::Divide,
            0,
            Operand::Input(0),
            Operand::Input(1),
        )];
        assert_eq!(run(&program, &[5.0, 0.0, 0.0, 0.0]), 0.0);
    }

    #[test]
    fn ln_of_nonpositive_is_zero() {
        let program = [Instruction::new(
            OpCode::Ln,
            0,
            Operand::Input(0),
            Operand::Input(1),
        )];
        assert_eq!(run(&program, &[-1.0, 0.0, 0.0, 0.0]), 0.0);
    }

    #[test]
    fn multiply_and_max() {
        let program = [
            Instruction::new(OpCode::Multiply, 0, Operand::Input(0), Operand::Input(1)),
            Instruction::new(OpCode::Max, 1, Operand::Register(0), Operand::Input(2)),
        ];
        assert_eq!(run(&program, &[2.0, 3.0, 5.0, 0.0]), 6.0);
    }

    #[test]
    fn divide_and_ln() {
        let program = [
            // divide 10 by 2, write to reg 0
            Instruction::new(OpCode::Divide, 0, Operand::Input(0), Operand::Input(1)),
            // ln of 5, write to reg 1
            Instruction::new(OpCode::Ln, 0, Operand::Register(0), Operand::Input(2)),
        ];
        assert_eq!(run(&program, &[10.0, 2.0, 0.0, 0.0]), (10.0_f32 / 2.0).ln());
    }

    #[test]
    fn exp_and_min() {
        let program = [
            Instruction::new(OpCode::Exp, 0, Operand::Input(0), Operand::Input(1)),
            Instruction::new(OpCode::Min, 1, Operand::Register(0), Operand::Input(2)),
        ];
        assert_eq!(run(&program, &[2.0, 3.0, 5.0, 0.0]), 2.0_f32.exp());
    }
}
