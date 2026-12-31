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

/*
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
*/
mod mutation;
mod population;
mod program;
mod selection;

use env::{cartpole::CartPole, pcgrng::PCGRng};
use mutation::BitFlipAndLengthMutation;
use mutation::BitFlipRate;
use mutation::SingleBitFlip;
use population::Population;
use selection::TopProportionSelection;

fn main() {
    let seed = 1;
    let mut rng = PCGRng::seed(seed);
    let mut env = CartPole::default();

    let mut pop = Population::new(
        100, // population_size
        10,  // elite_size
        TopProportionSelection { p: 0.2 },
        BitFlipAndLengthMutation {
            p: 0.6,
            length_mutation_rate: 0.05,
        },
        &mut rng,
    );

    println!(
        "Starting evolution with population size: {}, elite size: {}",
        pop.population_size(),
        pop.elite_size()
    );
    println!(
        "Selection strategy: TopProportionSelection with p = {}",
        0.2
    );
    println!(
        "Mutation strategy: BitFlipAndLengthMutation with p = {}, length_mutation_rate = {}",
        0.6, 0.05
    );

    let _ = pop.run_evolution(&mut env, &mut rng, 100);
}
