#[derive(PartialEq)]
#[derive(Debug)]
enum OpCode {  //2bits

    Add,
    Sub,
    Mult,
    Div

}

enum Source {  //3bits

    R0,
    R1,
    R2,
    R3,
    I0,
    I1,
    I2,
    I3
}

enum Dest {  //2bits

    R0,
    R1,
    R2,
    R3

}

struct Instruction { //10bits

    pub dst : Dest,
    pub op : OpCode,
    pub src1 : Source,
    pub src2 : Source

}



//Decode l'operation (2bits)
fn decode_op(x:u64)->OpCode{

     if  x ==0b00 {
        return OpCode::Add;
     }

     else if x==0b01 {
        return OpCode::Sub;
     }

     else if x==0b10 {
        return OpCode::Mult;
     }

     else {
        return OpCode::Div;
     }
}

//Decode l'operation (2bits)
fn decode_dest(x:u64)->Dest{

     if  x ==0b00 {
        return Dest::R0;
     }

     else if x==0b01 {
        return Dest::R1;
     }

     else if x==0b10 {
        return Dest::R2;
     }

     else {
        return Dest::R3;
     }
}

//Decode la source (3bits)
fn decode_src(x:u64)->Source{

     if  x ==0b000 {
        return Source::R0;
     }

     else if x==0b001 {
        return Source::R1;
     }

     else if x==0b010 {
        return Source::R2;
     }

     else if  x ==0b011 {
        return Source::R3;
     }

     else if x==0b100 {
        return Source::I0;
     }

     else if x==0b101 {
        return Source::I1;
     }

      else if  x ==0b110 {
        return Source::I2;
     }

     else {
        return Source::I3;
     }

}

//Decode l'Instruction (10 bits)
fn decode_inst(x:u64)->Instruction{

let it = x & 0b1111111111;  //exctraction de l'intruction

let it_op = it >> 8; 

let it_dest = (it >> 6) & 0b11; 

let it_src1 = (it >> 3) & 0b111; 

let it_src2 = it & 0b111; 

let inst = Instruction {

op : decode_op(it_op),

dst : decode_dest(it_dest),

src1 :decode_src(it_src1),

src2 : decode_src(it_src2),

};

return inst;


}

//Decode l'operation (60 bits) 
//fn decode_prog(x:u64)->[Instruction;6]{


//}

#[cfg(test)]
mod test_decode_op_div {
    use super::*;

    #[test]
    fn decode_div() {
        let result = decode_op(0b11);
        assert_eq!(result, OpCode::Div);
    }
    #[test]
     fn decode_mult() {
        let result = decode_op(0b10);
        assert_eq!(result, OpCode::Add);
   }
}