use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn parse_operand(s: &str) -> u16 {
    if s.starts_with("R") {
        let reg_num = s[1..].parse::<usize>().expect("Invalid register number");
        if reg_num > 3 {
            panic!("Register number out of bounds: {}", reg_num);
        }
        (reg_num as u16) | 0b100 // Set the 3rd bit to indicate it's a register
    } else {
        let input_num = s.parse::<usize>().expect("Invalid input number");
        if input_num > 3 {
            panic!("Input number out of bounds: {}", input_num);
        }
        (input_num as u16) & 0b011 // Ensure the 3rd bit is not set for inputs
    }
}

/// To read program from text file, we need to parse the instruction from string to u16
pub fn parse_instruction(s: &str) -> u16 {
    let parts: Vec<&str> = s.split_whitespace().collect();
    if parts.len() != 4 {
        panic!("Invalid instruction format: {}", s);
    }

    let opcode = match parts[0] {
        "ADD" => 0b000,
        "SUB" => 0b001,
        "MUL" => 0b010,
        "DIV" => 0b011,
        "LN" => 0b100,
        "EXP" => 0b101,
        "MAX" => 0b110,
        _ => panic!("Unknown opcode: {}", parts[0]),
    };

    let dst = parts[1].parse::<usize>().expect("Invalid destination register") & 0b11;
    let src1 = parse_operand(parts[2]);
    let src2 = parse_operand(parts[3]);

    (opcode as u16) | ((dst as u16) << 3) | ((src1 as u16) << 5) | ((src2 as u16) << 8)
}


// To open text file and read the program, we need to parse each line into an instruction
pub fn read_program_from_file(path: &str) -> Vec<u16> {
    let file = File::open(path).expect("Unable to open file");
    let reader = BufReader::new(file);
    let mut program = Vec::new();

    for line in reader.lines() {
        let raw = line.expect("Unable to read line");
        let trimmed = match raw.find('#') {
            Some(pos) => &raw[..pos],
            None => &raw,
        }
        .trim();
        if trimmed.is_empty() {
            continue;
        }
        program.push(parse_instruction(trimmed));
    }

    program
}