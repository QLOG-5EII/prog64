#[derive(Debug, Copy, Clone, PartialEq)]
enum OpCode {  //2bits

    Add,
    Sub,
    Mult,
    Div

}

#[derive(Debug, Copy, Clone, PartialEq)]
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

#[derive(Debug, Copy, Clone, PartialEq)]
enum Dest {  //2bits

    R0,
    R1,
    R2,
    R3

}

#[derive(Debug, Copy, Clone, PartialEq)]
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

//je verifie pas la taille des champs est bonne car
//Les valeurs reçues sont supposées valides,
//les valeurs du else seront a chque fois atteintes que quand on veut cette valeur
//ex : je n'aurais pas de cas ou j'ai 11111 pour le opcode
//puisque les masques et les décalages effectués dans decode_inst garantissent que chaque champ respecte sa taille d'encodage.
// aucune vérification supplémentaire n'est donc necessaire


//Decode l'Instruction (10 bits)
fn decode_inst(x:u64)->Instruction{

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
fn decode_prog(x:u64)->[Instruction;6]{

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

}

