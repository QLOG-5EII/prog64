use crate::{ State,prog::Instruction,prog::OpCode,prog::Dest,prog::Source};

#[derive(Debug, Copy, Clone, PartialEq)]
pub fn exe_inst(inst: Instruction, i : State, r : &mut [f32; 4] ){

   let source1 : f32;
   let source2 : f32;
   let result: f32 ;
       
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
   
     result = match inst.op {
        OpCode::Add => source1+source2,
        OpCode::Sub => source1-source2,
        OpCode::Mult => source1*source2,
        OpCode::Div => if source2 ==0.0 {1.0} //cas si le denominateur =0 pour eviter le renvoi de valeur indef
                       else {source1/source2}, //cas normal 
    };

     match inst.dst {
        Dest::R0 => r[0]=result,
        Dest::R1 => r[1]=result,
        Dest::R2 => r[2]=result,
        Dest::R3 => r[3]=result,
    };

}

#[derive(Debug, Copy, Clone, PartialEq)]
pub fn exe_prog(prog_dec : [Instruction;6], i :State )->f32{

     let mut r : [f32; 4] = [0.0;4];

     
     for n in 0..6 {

        exe_inst(prog_dec[n],i,&mut r);

     }

     return r[0];   //on retourne toujours le registre R0

}

