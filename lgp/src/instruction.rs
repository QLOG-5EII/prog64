//! Module de définition des instructions du programme
//!
//! Ce module définit les opcodes, les registres, les entrées,
//! les opérandes et la structure Instruction
//! Il contient également les tests unitaires associés

/// Operations available to the CPU
/// 
/// Each operation is encoded on a 3-bit opcode
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Opcode {
    Add,      // addition            (000)
    Sub,      // subtraction         (001)
    Mul,      // multiplication      (010)
    Div,      // division            (011)
    Ln,       // natural logarithm   (100)
    Exp,      // exponential         (101)
    Max,      // maximum             (110)
    Min,      // minimum             (111)
}

impl Opcode {
    /// Decodes an opcode bitstring
    /// 
    /// # Parameters
    ///
    /// - `bit_hex`: opcode bitstring
    ///
    /// # Return value
    ///
    /// An `Opcode` struct corresponding to the encoded opcode
    ///
    /// # Panics
    ///
    /// - `bit_hex` can not be greater than 7
    pub fn choose_opcode(bit_hex: u8) -> Opcode {
        match bit_hex {
            0 => Opcode::Add,
            1 => Opcode::Sub,
            2 => Opcode::Mul,
            3 => Opcode::Div,
            4 => Opcode::Ln,
            5 => Opcode::Exp,
            6 => Opcode::Max,
            7 => Opcode::Min,
            _ => panic!("opcode invalide"),
        }
    }
}



/// Registers available in the CPU
/// 
/// Each register is encoded on 2 bits
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Register {
    R0,           // register 0   (00)
    R1,           // register 1   (01)
    R2,           // register 2   (10)
    R3,           // register 3   (11)
}

impl Register {
    /// Decodes a register bitstring
    ///
    /// # Parameters
    ///
    /// - `num_registre`: instruction bitstring
    ///
    /// # Return value
    ///
    /// A `Register` struct corresponding to the encoded register
    /// 
    /// # Panics
    /// 
    /// - `num_registre` can not be greater than 3
    pub fn choose_register(num_registre: u8) -> Register {
        match num_registre {
            0 => Register::R0,
            1 => Register::R1,
            2 => Register::R2,
            3 => Register::R3,
            _ => panic!("Registre invalide"),
        }
    }

    /// Encodes a `Register` struct into an index
    ///
    /// # Return value
    ///
    /// The register index
    pub fn index_registre(&self) -> usize {
        match self {
            Register::R0 => 0,
            Register::R1 => 1,
            Register::R2 => 2,
            Register::R3 => 3,
        }
    }
}



/// Available inputs
/// 
/// Each register is encoded on 2 bits
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Input {
    I0,        // input 0   (00)
    I1,        // input 1   (01)
    I2,        // input 2   (10)
    I3,        // input 3   (11)
}

impl Input {
    /// Decodes an input bitstring
    ///
    /// # Parameters
    ///
    /// - `num_input`: input bitstring
    ///
    /// # Return value
    ///
    /// An `Input` struct corresponding to the encoded input
    /// 
    /// # Panics
    /// 
    /// - `num_input` can not be greater than 3
    pub fn choose_input(num_input: u8) -> Input {
        match num_input {
            0 => Input::I0,
            1 => Input::I1,
            2 => Input::I2,
            3 => Input::I3,
            _ => panic!("input invalide"),
        }
    }

    /// Encodes an `Input` struct into an index
    ///
    /// # Return value
    ///
    /// The input index
    pub fn index_input(&self) -> usize {
        match self {
            Input::I0 => 0,
            Input::I1 => 1,
            Input::I2 => 2,
            Input::I3 => 3,
        }
    }
}



/// Operands available to an instruction
/// 
/// Each operand is encoded on 3 bits
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Operand {
    Register(Register),
    Input(Input),
}



/// Program instruction containing an operation, a destination register
/// and two operands to be used by the operation
/// 
/// # Fields
///
/// - `opcode`: opcode of the operation to be done
/// - `output`: register where the result will be stored
/// - `operande1`: first operand
/// - `operande2`: second operand
#[derive(Debug, PartialEq)]
pub struct Instruction {
    pub opcode: Opcode,             // operation
    pub output: Register,           // destination register
    pub operande1: Operand,         // 1st operand
    pub operande2: Operand,         // 2nd operand
}

#[cfg(test)]
mod tests {
    use super::*;

    // checks if every number from 0 to 7 correspond to an opcode
    #[test]
    fn test_choose_opcode_valide() {
        assert_eq!(Opcode::choose_opcode(0), Opcode::Add);
        assert_eq!(Opcode::choose_opcode(1), Opcode::Sub);
        assert_eq!(Opcode::choose_opcode(2), Opcode::Mul);
        assert_eq!(Opcode::choose_opcode(3), Opcode::Div);
        assert_eq!(Opcode::choose_opcode(4), Opcode::Ln);
        assert_eq!(Opcode::choose_opcode(5), Opcode::Exp);
        assert_eq!(Opcode::choose_opcode(6), Opcode::Max);
        assert_eq!(Opcode::choose_opcode(7), Opcode::Min);
    }

    // checks if an invalid opcode index provokes a panic
    #[test]
    #[should_panic(expected = "opcode invalide")]
    fn test_choose_opcode_invalide() {
        Opcode::choose_opcode(8);
        //Opcode::choose_opcode(15);
    }

    // checks if every number from 0 to 3 correspond to a register
    #[test]
    fn test_choose_register_valide() {
        assert_eq!(Register::choose_register(0), Register::R0);
        assert_eq!(Register::choose_register(1), Register::R1);
        assert_eq!(Register::choose_register(2), Register::R2);
        assert_eq!(Register::choose_register(3), Register::R3);
    }

    // checks if an invalid register index provokes a panic
    #[test]
    #[should_panic(expected = "Registre invalide")]
    fn test_choose_register_invalide() {
        Register::choose_register(4);
        // Register::choose_register(10);
    }

    
    // checks if every number from 0 to 3 correspond to an input
    #[test]
    fn test_choose_input_valide() {
        assert_eq!(Input::choose_input(0), Input::I0);
        assert_eq!(Input::choose_input(1), Input::I1);
        assert_eq!(Input::choose_input(2), Input::I2);
        assert_eq!(Input::choose_input(3), Input::I3);
    }

    // checks if an invalid input index provokes a panic
    #[test]
    #[should_panic(expected = "input invalide")]
    fn test_choose_input_invalide() {
        Input::choose_input(4);
        Input::choose_input(10);
    }

    // checks if every input is correctly encoded into an index
    #[test]
    fn test_index_input() {
        assert_eq!(Input::I0.index_input(), 0);
        assert_eq!(Input::I1.index_input(), 1);
        assert_eq!(Input::I2.index_input(), 2);
        assert_eq!(Input::I3.index_input(), 3);
    }

    // checks if every register is correctly encoded into an index
    #[test]
    fn test_index_registre() {
        assert_eq!(Register::R0.index_registre(), 0);
        assert_eq!(Register::R1.index_registre(), 1);
        assert_eq!(Register::R2.index_registre(), 2);
        assert_eq!(Register::R3.index_registre(), 3);
    }
}
