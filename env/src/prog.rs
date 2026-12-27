#[derive(Debug, Copy, Clone, PartialEq)]
pub enum OpCode {  //2bits

    Add, //00
    Sub,//01
    Mult,//10
    Div //11

}

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum Source {  //3bits

    R0,  //000
    R1,  //001
    R2,  //010
    R3,  //011
    I0,  //100
    I1,  //101
    I2,  //110
    I3   //111
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum Dest {  //2bits

    R0, //00
    R1, //01
    R2, //10
    R3 //11

}

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Instruction { //10bits

    pub dst : Dest,
    pub op : OpCode,
    pub src1 : Source,
    pub src2 : Source

}



//Decode l'operation (2bits)
pub fn decode_op(x:u64)->OpCode{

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
pub fn decode_dest(x:u64)->Dest{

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
pub fn decode_src(x:u64)->Source{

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

//je verifie pas la taille des champs est bonne car
//Les valeurs reçues sont supposées valides,
//les valeurs du else seront a chque fois atteintes que quand on veut cette valeur
//ex : je n'aurais pas de cas ou j'ai 11111 pour le opcode
//puisque les masques et les décalages effectués dans decode_inst garantissent que chaque champ respecte sa taille d'encodage.
// aucune vérification supplémentaire n'est donc necessaire


//Decode l'Instruction (10 bits)
pub fn decode_inst(x:u64)->Instruction{

let it = x & 0b1111111111;  //exctraction de l'intruction (10 premiers bits)
//pas de gestion de position de l'inst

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
pub fn decode_prog(x:u64)->[Instruction;6]{

   //initialisation du tableau qui va stocker toutes les inst du programme
   let mut prog : [Instruction; 6] = [Instruction {op : OpCode :: Add , dst : Dest :: R0, src1 : Source :: R1, src2 : Source :: R2 };6];
   
   let mut dec = 0;

   for n in 0..6 {

     prog[n] = decode_inst (x >> dec); 

      dec+=10;
   }

   return prog; 
}

#[cfg(test)]
mod test_decode{
    use super::*;

    #[test]
    fn decode_div() { //test de l'opcode division
        let result = decode_op(0b11);
        assert_eq!(result, OpCode::Div);
    }
    #[test]
     fn decode_mult() { //test de l'opcode multiplication
        let result = decode_op(0b10);
        assert_eq!(result, OpCode::Mult);
   }
    #[test]
     fn decode_R2() { //test de la source R2
        let result = decode_src(0b010);
        assert_eq!(result, Source::R2);
   }
    #[test]
     fn decode_I3() { //test de la source I3
        let result = decode_src(0b111);
        assert_eq!(result, Source::I3);
   }
    #[test]
     fn decode_R1() { //test de la destination R1
        let result = decode_dest(0b01);
        assert_eq!(result, Dest::R1);
   }

//test de la fonction de deocdage d'instruction 
// intruction a decoder : Mult R3,R2,R3 
       #[test]
     fn decode_inst1() {
        let result = decode_inst(0b1011110011);
        assert_eq!(result.dst, Dest::R3);
        assert_eq!(result.op, OpCode::Mult);
        assert_eq!(result.src1, Source::I2);
        assert_eq!(result.src2, Source::R3);

   }

       #[test]
     fn decode_prog1() {
        let result = decode_prog(0b1111_1000101010_0001110011_1111111010_1010001011_0101000110_0000100101);
        assert_eq!(result[0].dst, Dest::R0);
        assert_eq!(result[0].op, OpCode::Add);
        assert_eq!(result[0].src1, Source::I0);
        assert_eq!(result[0].src2, Source::I1);

        assert_eq!(result[1].dst, Dest::R1);
        assert_eq!(result[1].op, OpCode::Sub);
        assert_eq!(result[1].src1, Source::R0);
        assert_eq!(result[1].src2, Source::I2);

        assert_eq!(result[2].dst, Dest::R2);
        assert_eq!(result[2].op, OpCode::Mult);
        assert_eq!(result[2].src1, Source::R1);
        assert_eq!(result[2].src2, Source::R3);

        assert_eq!(result[3].dst, Dest::R3);
        assert_eq!(result[3].op, OpCode::Div);
        assert_eq!(result[3].src1, Source::I3);
        assert_eq!(result[3].src2, Source::R2);

        assert_eq!(result[4].dst, Dest::R1);
        assert_eq!(result[4].op, OpCode::Add);
        assert_eq!(result[4].src1, Source::I2);
        assert_eq!(result[4].src2, Source::R3);

        assert_eq!(result[5].dst, Dest::R0);
        assert_eq!(result[5].op, OpCode::Mult);
        assert_eq!(result[5].src1, Source::I1);
        assert_eq!(result[5].src2, Source::R2);

   }

}

