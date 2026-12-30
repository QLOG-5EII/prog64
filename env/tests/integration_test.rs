use env::cartpole::CartPole;
use env::lgp::{LgpConfig, training};

#[test]
fn test_lgp() {
    //l'entrainement ne dépasse pas 60bits
    let config = LgpConfig {
        population_size: 20,
        generations: 5,
        mutation_rate: 0.1,
        selection_rate: 0.5,
        nb_episode: 3,
        seed: 42,
    };

    let mut env = CartPole::default();
    let best = training(&config, &mut env);

    assert_eq!(best.program >> 60, 0);
    assert!(best.score.is_finite());
}

#[test]
fn test_training1() {
    // les meilleurs programmes doivent être identiques
    let config = LgpConfig {
        population_size: 10,
        generations: 5,
        mutation_rate: 0.1,
        selection_rate: 0.5,
        nb_episode: 3,
        seed: 123,
    };
    let mut env1 = CartPole::default();
    let mut env2 = CartPole::default();
    let best_program1 = training(&config, &mut env1);
    let best_program2 = training(&config, &mut env2);

    assert_eq!(best_program1.program, best_program2.program);
    assert_eq!(best_program1.score, best_program2.score);
}
