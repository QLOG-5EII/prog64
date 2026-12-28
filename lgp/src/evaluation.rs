use crate::execution::execute_programme_64b;
use crate::interpreteur::decode_instruction_64b;

use env::{Environment, cartpole::CartPole, pcgrng::PCGRng};
///episode = simulation jusqua la fin
///

/// evaluate_episode evalue la valeur un épisode complet d'un programme
/// Elle exécute succecssivement les intructions jus'au condition darret d'un programme
///
/// # Arguments
///
/// * programme - Programme complet codé sur 64 bits.
/// * env : environnement carpole
///
/// # Returns
///
/// Retourne le score de cet episode
pub fn evaluate_episode(program: u64, env: &mut CartPole,rng: &mut PCGRng) -> f32 {
    let instructions = decode_instruction_64b(program);
    let mut score = 0.0;
    //let mut registre = [0.0; 4];

    //let mut rng = PCGRng::seed(0);
    let mut state = env.reset(rng); //retourn l'etat

    loop {
        //les registe a zero de base ?
        let mut registre = [0.0; 4];
        let registers = execute_programme_64b(&instructions, &mut registre, &state); // tab de 5 pour chaq prog

        let output = registers[0];

        let action = if output >= 0.0 { 1.0 } else { -1.0 };

        let (next_state, reward, done) = env.step(action, rng);

        score += reward;
        state = next_state;

        if done {
            break;
        }
    }

    score
}


//evaluer sur nb episode 

pub fn evaluate_nb_episode(program: u64, env: &mut CartPole, nb_episodes: usize, seed: u64) -> f32 {
    let mut rng = PCGRng::seed(seed);
    let mut total = 0.0;
    for _ in 0..nb_episodes {
        total += evaluate_episode(program, env, &mut rng);
    }
   let score_final  =  total / nb_episodes as f32 ;

   score_final
}

#[cfg(test)]
mod tests {
    use super::*;
    use env::cartpole::CartPole;
    use env::pcgrng::PCGRng;

    #[test]
    fn test_evaluate_episode() {
        let mut cartpole = CartPole::default();
        let mut rng = PCGRng::seed(0);

        let program: u64 = 0b1100110010000110001110011101110101100010100100000011001101001111;

        let score = evaluate_episode(program, &mut cartpole, &mut rng);

        println!("Score obtenu : {}", score);
    }

    #[test]
fn test_evaluate_nb_episode() {
    let mut cartpole = CartPole::default();

    let program: u64 = 0b1100110010000110001110011101110101100010100100000011001101001111;

    let nb_episodes = 15;
    let seed = 0;

    let score = evaluate_nb_episode(program,&mut cartpole,nb_episodes, seed);

    println!("Score moyen sur {} épisodes : {}", nb_episodes, score);

    assert!(score.is_finite());
}

#[test]
fn test_evaluate_nb_episode_deux() {
    let program: u64 = 0b1100110010000110001110011101110101100010100100000011001101001111;

    let mut cartpole1 = CartPole::default();
    let mut cartpole2 = CartPole::default();

    let score1 = evaluate_nb_episode(program, &mut cartpole1, 15, 42);
    let score2 = evaluate_nb_episode(program, &mut cartpole2, 15, 42);

    assert_eq!(score1, score2);
}
}


