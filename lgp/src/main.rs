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
