use env::{
    cartpole::CartPole, 
//    Environment, 
    pcgrng::PCGRng,
//    prog::decode_prog,
//    prog::Instruction,
//    interpreteur::exe_prog,
    lgp::LgpConfig,
    lgp::training,
};

//use rand::{TryRng};

fn main() {
    let seed = 1;
    //let mut rng = PCGRng::seed(seed);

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

/*  let mut total_reward = 0.0;

    let mut etat_init = env.reset(&mut rng);

    let prog_bin =rng.try_next_u64().unwrap();

    let prog_dec : [Instruction;6] = decode_prog(prog_bin);

    loop {
        let action = (exe_prog(prog_dec,etat_init)) as f32;
        let (etat, reward, done) = env.step(action, &mut rng);
        etat_init=etat;

        total_reward += reward;
        if done {
            break;
        }
    }

    println!("Total reward: {}", total_reward)*/
}
