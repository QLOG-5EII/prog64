use env::{
    cartpole::CartPole, 
    pcgrng::PCGRng,
    lgp::LgpConfig,
    lgp::training,
};

//use rand::{TryRng};

fn main() {
    let seed = 1;

    let config = LgpConfig {
        population_size: 50,
        generations: 20,
        mutation_rate: 0.01,
        selection_rate: 0.5,
        nb_episode: 10,
        seed,
    };

    let mut env = CartPole::default();

    let best = training(&config, &mut env);

    println!("Final best program: {:060b}, score: {}", best.program, best.score);
}
