use rand::{Rng, RngExt};

use crate::{
    Environment, Score, State,
    interpreteur::exe_prog,
    prog::{Instruction, decode_prog},
    pcgrng::PCGRng
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Program {
    pub program: u64,
    pub score: Score,
}

pub struct LgpConfig {
    pub population_size: usize,
    pub generations: usize,
    pub mutation_rate: f64,
    pub selection_rate: f32,
    pub nb_episode: usize,
    pub proba: f64,
}
/*
pub fn evaluation<E: Environment, R: Rng>(program: &Program, env: &mut E, rng: &mut R, nb_episode: usize) -> Score {
}

pub fn selection(population: &[Program], selection_rate: f32) -> Program {
    
}
*/

pub fn mutation<R: Rng>(program: &Program, rng: &mut R, proba: f64) -> Program
{
    let mut new_program = program.program;
    for i in 0..60 {
        if rng.random_bool(proba){
            new_program ^= 1 << i; // inverser le bit i
        }
    }
    Program {
        program: new_program,
        score: program.score,
    }
}

#[cfg(test)]
mod test_lgp{
    use super::*;

    #[test]
    fn test_mutation0() { //test de la fonction mutation avec une proba de 0
        let program = Program { program: 0b1010, score: 0.0 };
        let mut rng = PCGRng::seed(0);
        let new_program = mutation(&program, &mut rng, 0.0);
        assert_eq!(new_program.program, program.program); // le programme ne doit pas changer
    }

    #[test]
    fn test_mutation1() { //test de la fonction mutation avec une proba de 1
        let program = Program { program: 0b1010, score: 0.0 };
        let mut rng = PCGRng::seed(0);
        let new_program = mutation(&program, &mut rng, 1.0);
        assert_eq!(new_program.program, program.program); // le programme doit changer
    }
}