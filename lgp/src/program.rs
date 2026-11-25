use rand::RngExt;

#[derive(Clone)]
pub struct Program {
    pub instructions: Vec<Instruction>,
}

// The program has 8 basic instructions: +, −, ×, ÷, ln, exp, max, min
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

impl OpCode {
    pub fn from_u32(value: u16) -> Option<OpCode> {
        match value & 0b111 {
            0 => Some(OpCode::Add),
            1 => Some(OpCode::Subtract),
            2 => Some(OpCode::Multiply),
            3 => Some(OpCode::Divide),
            4 => Some(OpCode::Ln),
            5 => Some(OpCode::Exp),
            6 => Some(OpCode::Max),
            7 => Some(OpCode::Min),
            _ => None,
        }
    }
}


// 11-bit encoding packed into a u16
//- bit 0-2: opcode (3 bits)
//- bit 3-4: destination (2 bits)
//- bit 5-7: input1 (3 bits, avec MSB indique si on prendre input depuis input (state parameter) or registre)
//- bit 8-10: input2 (3 bits, avec MSB indique si on prendre input depuis input (state parameter) or registre)

// Return value is expected to be in register 0, which is the first register. The other registers are used for intermediate results.

#[derive(Clone, Copy)]
pub struct Instruction(pub u16);

// Operand can be coming from either an input (state parameter) or a register
enum Operand {
    Input(usize),
    Register(usize),
}


impl Instruction {
    fn opcode(&self) -> OpCode {
        OpCode::from_u32(self.0 & 0b111).unwrap()
    }

    fn dst(&self) -> usize {
        ((self.0 >> 3) & 0b11) as usize
    }

    fn src1(&self) -> Operand {
        let src1 = (self.0 >> 5) & 0b111;
        if src1 & 0b100 == 0 {
            Operand::Input((src1 & 0b011) as usize)
        } else {
            Operand::Register((src1 & 0b011) as usize)
        }
    }

    fn src2(&self) -> Operand {
        let src2 = (self.0 >> 8) & 0b111;
        if src2 & 0b100 == 0 {
            Operand::Input((src2 & 0b011) as usize)
        } else {
            Operand::Register((src2 & 0b011) as usize)
        }
    }
}

impl Program {
    pub fn from_file(path: &str) -> Program {
        let instructions = crate::tools::read_program_from_file(path);
        let instructions = instructions.into_iter().map(Instruction).collect();
        Program { instructions }
    }
    pub fn execute(&self, input: &[f32]) -> f32 {
        let mut registers = [0.0; 4];                       // 4 placeholder registers for intermediate results

        // Take a reference of the instructions vector to avoid moving it
        for instruction in &self.instructions {
            let opcode = instruction.opcode();
            let dst = instruction.dst();
            let src1 = match instruction.src1() {
                Operand::Input(i) => input[i],
                Operand::Register(i) => registers[i],
            };
            let src2 = match instruction.src2() {
                Operand::Input(i) => input[i],
                Operand::Register(i) => registers[i],
            };

            registers[dst] = match opcode {
                OpCode::Add => src1 + src2,
                OpCode::Subtract => src1 - src2,
                OpCode::Multiply => src1 * src2,
                OpCode::Divide => src1 / src2,
                OpCode::Ln => src1.ln(),
                OpCode::Exp => src1.exp(),
                OpCode::Max => src1.max(src2),
                OpCode::Min => src1.min(src2),
            };
        }

        registers[0]
    }

    pub fn mutate(&mut self, rng: &mut impl rand::Rng) {
        // Randomly change a bit in one of the instructions

        let instruction_index = rng.random_range(0..self.instructions.len());
        let instruction = &mut self.instructions[instruction_index];

        // Randomly choose to mutate opcode, dst, src1, or src2
        let field_to_mutate = rng.random_range(0..4);
        match field_to_mutate {
            0 => { // Mutate opcode
                let new_opcode = rng.random_range(0..8) as u16;
                *instruction = Instruction((instruction.0 & !0b111) | new_opcode);
            },
            1 => { // Mutate dst
                let new_dst = rng.random_range(0..4) as u16;
                *instruction = Instruction((instruction.0 & !(0b11 << 3)) | (new_dst << 3));
            },
            2 => { // Mutate src1
                let new_src1 = rng.random_range(0..8) as u16; // 3 bits for src1
                *instruction = Instruction((instruction.0 & !(0b111 << 5)) | (new_src1 << 5));
            },
            3 => { // Mutate src2
                let new_src2 = rng.random_range(0..8) as u16; // 3 bits for src2
                *instruction = Instruction((instruction.0 & !(0b111 << 8)) | (new_src2 << 8));
            },
            _ => unreachable!(),
        }
    }

    pub fn generate_random_program(rng: &mut impl rand::Rng, length: usize) -> Program {

        // Generate a random program with the given number of instructions. 
        // Each instruction is randomly generated with random opcode, dst, src1, and src2, fit in 11 bits
        let mut instructions = Vec::with_capacity(length);
        for _ in 0..length {
            let opcode = rng.random_range(0..8) as u16;
            let dst = rng.random_range(0..4) as u16;
            let src1 = rng.random_range(0..8) as u16; // 3 bits for src1
            let src2 = rng.random_range(0..8) as u16; // 3 bits for src2
            let instruction = Instruction(opcode | (dst << 3) | (src1 << 5) | (src2 << 8));
            instructions.push(instruction);
        }
        Program { instructions }
    }
}


#[cfg(test)]
mod tests {
    // Import the necessary items from the parent module
    use super::*;

    #[test]
    fn test_execute() {
        let program = Program {
            instructions: vec![
                Instruction(0b000100000000), // ADD R0, input[0], input[1]
                Instruction(0b001101001001), // SUB R1, input[2], input[3]
            ],
        };
        let input = [1.0, 2.0, 3.0, 4.0];
        // expect I1: Ro = 1.0 + 2.0 = 3.0, I2: R1 = 3.0 - 4.0 = -1.0, return R0 = 3.0
        // expect I2: R1 = 3.0 - 4.0 = -1.0, return R0 = 3.0
        let result = program.execute(&input);

        // Assert that the result is as expected
        assert_eq!(result, 3.0);
    }
}
