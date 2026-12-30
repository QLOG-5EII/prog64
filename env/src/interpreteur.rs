use crate::{
    State, decodeur::Dest, decodeur::Instruction, decodeur::NB_INST, decodeur::OpCode,
    decodeur::Source,
};

/// permet d'executer une instruction
pub fn exe_inst(inst: Instruction, i: State, r: &mut [f32; 4]) {
    let source1: f32;
    let source2: f32;
    let result: f32;

    source1 = match inst.src1 {
        Source::R0 => r[0],
        Source::R1 => r[1],
        Source::R2 => r[2],
        Source::R3 => r[3],
        Source::I0 => i[0],
        Source::I1 => i[1],
        Source::I2 => i[2],
        Source::I3 => i[3],
    };

    source2 = match inst.src2 {
        Source::R0 => r[0],
        Source::R1 => r[1],
        Source::R2 => r[2],
        Source::R3 => r[3],
        Source::I0 => i[0],
        Source::I1 => i[1],
        Source::I2 => i[2],
        Source::I3 => i[3],
    };

    result = match inst.op {
        OpCode::Add => source1 + source2,
        OpCode::Sub => source1 - source2,
        OpCode::Mult => source1 * source2,
        OpCode::Div => {
            if source2 == 0.0 {
                1.0
            }
            //cas si le denominateur =0 pour eviter le renvoi de valeur indef
            else {
                source1 / source2
            }
        } //cas normal
    };

    match inst.dst {
        Dest::R0 => r[0] = result,
        Dest::R1 => r[1] = result,
        Dest::R2 => r[2] = result,
        Dest::R3 => r[3] = result,
    };
}

///permet d'executer un programme entier
pub fn exe_prog(prog_dec: [Instruction; NB_INST], i: State) -> f32 {
    let mut r: [f32; 4] = [0.0; 4];

    for n in 0..NB_INST {
        exe_inst(prog_dec[n], i, &mut r);
    }

    return r[0]; //on retourne toujours le registre R0
}

#[cfg(test)]
mod test_interpreteur_inst {
    use super::*;
    #[test]
    fn exe_inst1() {
        //verification addition
        let inst1: Instruction = Instruction {
            op: OpCode::Add,
            src1: Source::R1,
            src2: Source::R3,
            dst: Dest::R0,
        };

        let i: State = [1.1, 2.3, 4.2, 9.0];

        let mut r: [f32; 4] = [0.0, 4.0, 3.0, 1.1];

        exe_inst(inst1, i, &mut r);
        assert_eq!(r[0], 5.1);
    }
    #[test]
    fn exe_inst2() {
        //verification comportement division par zero
        let inst2: Instruction = Instruction {
            op: OpCode::Div,
            src1: Source::R1,
            src2: Source::I3,
            dst: Dest::R0,
        };

        let i: State = [1.1, 2.3, 4.2, 0.0];

        let mut r: [f32; 4] = [0.0, 4.0, 3.0, 1.1];

        exe_inst(inst2, i, &mut r);
        assert_eq!(r[0], 1.0);
    }

    #[test]
    fn exe_inst3() {
        //verification division normal
        let inst3: Instruction = Instruction {
            op: OpCode::Div,
            src1: Source::R1,
            src2: Source::I3,
            dst: Dest::R1,
        };

        let i: State = [1.1, 2.0, 4.2, 3.0];

        let mut r: [f32; 4] = [0.0, 9.0, 3.0, 1.1];

        exe_inst(inst3, i, &mut r);
        assert_eq!(r[1], 3.0);
    }

    #[test]
    fn exe_inst4() {
        //verification soustraction
        let inst4: Instruction = Instruction {
            op: OpCode::Sub,
            src1: Source::I2,
            src2: Source::I3,
            dst: Dest::R1,
        };

        let i: State = [1.1, 2.0, 4.0, 3.0];

        let mut r: [f32; 4] = [0.0, 9.0, 3.0, 1.1];

        exe_inst(inst4, i, &mut r);
        assert_eq!(r[1], 1.0);
    }

    #[test]
    fn exe_inst5() {
        //verifie que les registres non concernes ne soient pas modifier
        let inst5: Instruction = Instruction {
            op: OpCode::Sub,
            src1: Source::I2,
            src2: Source::I3,
            dst: Dest::R1,
        };

        let i: State = [1.1, 2.0, 4.0, 3.0];

        let mut r: [f32; 4] = [0.0, 9.0, 3.0, 1.1];

        exe_inst(inst5, i, &mut r);
        assert_eq!(r[3], 1.1);
    }

    #[test]
    fn exe_inst6() {
        //verification multiplication
        let inst6: Instruction = Instruction {
            op: OpCode::Mult,
            src1: Source::I2,
            src2: Source::R0,
            dst: Dest::R1,
        };

        let i: State = [1.1, 2.0, 4.0, 3.0];

        let mut r: [f32; 4] = [0.0, 9.0, 3.0, 1.1];

        exe_inst(inst6, i, &mut r);
        assert_eq!(r[1], 0.0);
    }
}

#[cfg(test)]
mod test_interpreteur_prog {
    use super::*;
    #[test]
    fn exe_prog1() {
        //verification de la bonne execution d'un programme entier

        let i: State = [2.0, 3.0, 4.0, 5.0];

        let inst0: Instruction = Instruction {
            op: OpCode::Add,
            src1: Source::I0,
            src2: Source::I1,
            dst: Dest::R1,
        };

        let inst1: Instruction = Instruction {
            op: OpCode::Mult,
            src1: Source::R1,
            src2: Source::I2,
            dst: Dest::R2,
        };

        let inst2: Instruction = Instruction {
            op: OpCode::Sub,
            src1: Source::R2,
            src2: Source::I3,
            dst: Dest::R3,
        };

        let inst3: Instruction = Instruction {
            op: OpCode::Div,
            src1: Source::R3,
            src2: Source::I1,
            dst: Dest::R0,
        };

        let inst4: Instruction = Instruction {
            op: OpCode::Add,
            src1: Source::R0,
            src2: Source::I0,
            dst: Dest::R2,
        };

        let inst5: Instruction = Instruction {
            op: OpCode::Sub,
            src1: Source::R2,
            src2: Source::I3,
            dst: Dest::R3,
        };

        let prog_dec: [Instruction; 6] = [inst0, inst1, inst2, inst3, inst4, inst5];

        let result: f32 = exe_prog(prog_dec, i);
        assert_eq!(result, 5.0);
    }
}
