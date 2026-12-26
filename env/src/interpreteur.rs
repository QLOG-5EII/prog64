use crate::{ State,prog::Instruction,prog::OpCode,prog::Dest,prog::Source};

fn exe_inst(inst: Instruction, i : State, r : &mut [f32; 4] ){

   let source1 : f32;
       
    source1=match inst.src1 {
        Source::R0 => r[0],
        Source::R1 => r[1],
        Source::R2 => r[2],
        Source::R3 => r[3],
        Source::I0 => i[0],
        Source::I1 => i[1],
        Source::I2 => i[2],
        Source::I3 => i[3],

    };

        source2=match inst.src2 {
        Source::R0 => r[0],
        Source::R1 => r[1],
        Source::R2 => r[2],
        Source::R3 => r[3],
        Source::I0 => i[0],
        Source::I1 => i[1],
        Source::I2 => i[2],
        Source::I3 => i[3],

    };
   
   
      match inst.op {
        OpCode::Add => +,
        OpCode::Sub => -,
        Opcode::Mult => *,
        Opcode::Div => /,
    }



}

fn exe_prog(prog_dec : [Instruction;6], i :State )->f32{

     let mut r : [f32; 4] = [0.0;4];

     
     for n in 0..6 {

        exe_inst(prog_dec[n],i,&mut r);

     }

     return r[0];   //on retourne toujours le registre R0

}