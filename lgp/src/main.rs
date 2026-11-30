/*
mod program;
mod tools;
mod population;

use env::{cartpole::CartPole, pcgrng::PCGRng};
use population::Population;

fn main() {
    let seed = 1;
    let mut rng = PCGRng::seed(seed);
    let mut env = CartPole::default();

    let mut pop = Population::new(&mut rng);
    pop.run_evolution(&mut env, &mut rng, 100);
}

*/

mod program;

use env::pcgrng::PCGRng;
use program::Program;

fn main() {
    let seed = 1;
    let mut rng = PCGRng::seed(seed);

    let program = Program::generate_random_program(&mut rng);
    let state = [0.0, 0.0, 0.0, 0.0];
    let action = program.execute(&state);

    println!("genome = {:#018x}", program.genome());
    println!("action = {action}");
}