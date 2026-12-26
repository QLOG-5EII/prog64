use crate::{ State,prog::Instruction,prog::OpCode,prog::Dest,prog::Source};

fn exe_inst(inst: Instruction, i : State, r : &mut [f32; 4] ){



}

fn exe_prog(prog_dec : [Instruction;6], i :State )->f32{

     let mut r : [f32; 4] = [0.0;4];

     
     for n in 0..6 {

        exe_inst(prog_dec[n],i,&mut r);

     }

     return r[0];   //on retourne toujours le registre R0

}