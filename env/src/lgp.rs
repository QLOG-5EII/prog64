use rand::{Rng, RngExt};

use crate::{
    Environment, Score,
    decodeur::NB_INST,
    decodeur::{Instruction, decode_prog},
    interpreteur::exe_prog,
    pcgrng::PCGRng,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Program {
    pub program: u64,
    pub score: Score,
}

/// Configuration for the LGP training process
pub struct LgpConfig {
    pub population_size: usize,
    pub generations: usize,
    pub mutation_rate: f64,
    pub selection_rate: f32,
    pub nb_episode: usize,
    pub seed: u64,
}

/// Evaluation d'un programme sur un environnement donné sur un certain nombre d'épisodes
pub fn evaluation<E: Environment, R: Rng>(
    program: &Program,
    env: &mut E,
    rng: &mut R,
    nb_episode: usize,
) -> Score {
    let prog: [Instruction; NB_INST] = decode_prog(program.program);
    let mut total_score = 0.0;

    if nb_episode == 0 {
        return 0.0;
    }
    for _ in 0..nb_episode {
        let mut state = env.reset(rng);

        loop {
            let action = exe_prog(prog, state);
            let (next_state, reward, done) = env.step(action, rng);
            total_score += reward;
            state = next_state;
            if done {
                break;
            }
        }
    }
    total_score / (nb_episode as Score) //moyenne des scores sur les épisodes
}

/// Selection des meilleurs programmes dans une population donnée,
/// en fonction de leur score, et en conservant un certain pourcentage de la population.
pub fn selection(population: &[Program], selection_rate: f32) -> Vec<Program> {
    if population.is_empty() {
        return Vec::new();
    }
    let mut selected: Vec<Program> = population.to_vec();
    selected.sort_by(|a, b| b.score.total_cmp(&a.score));
    selected.truncate(((population.len() as f32 * selection_rate.clamp(0.0, 1.0)) as usize).max(1));
    selected
}

/// Mutation d'un programme donné, en inversant aléatoirement certains bits du programme
pub fn mutation<R: Rng>(program: &Program, rng: &mut R, mutation_rate: f64) -> Program {
    let mut new_program = program.program;
    for i in 0..60 {
        if rng.random_bool(mutation_rate) {
            new_program ^= 1 << i; // inverser le bit i
        }
    }
    Program {
        program: new_program,
        score: 0.0,
    }
}

/// Entraînement d'une population de programmes sur un environnement donné
pub fn training<E: Environment>(config: &LgpConfig, env: &mut E) -> Program {
    let mut rng = PCGRng::seed(config.seed);
    let mut population: Vec<Program> = (0..config.population_size)
        .map(|_| Program {
            program: rng.random::<u64>() & ((1u64 << 60) - 1),
            score: 0.0,
        })
        .collect();

    if config.population_size == 0 || config.generations == 0 {
        return Program {
            program: 0,
            score: Score::NEG_INFINITY,
        };
    }

    let mut best = Program {
        program: population[0].program,
        score: Score::NEG_INFINITY,
    };

    for generation in 0..config.generations {
        for p in population.iter_mut() {
            p.score = evaluation(p, env, &mut rng, config.nb_episode);
        }

        let selected = selection(&population, config.selection_rate);
        if selected[0].score > best.score {
            best = selected[0];
        }
        println!(
            "Generation {}: Best program: {:060b}, score: {}",
            generation + 1,
            best.program,
            best.score
        );

        //copie des programmes selectionnés
        let mut new_p: Vec<Program> = selected.clone();

        while new_p.len() < config.population_size {
            let parent = selected[rng.random_range(0..selected.len())];
            let child = mutation(&parent, &mut rng, config.mutation_rate);
            new_p.push(child);
        }

        population = new_p;
    }

    best
}

#[cfg(test)]
mod test_lgp {
    use super::*;
    use crate::cartpole::CartPole;

    #[test]
    fn test_mutation0() {
        //test de la fonction mutation avec une proba de 0
        let program = Program {
            program: 0b1010,
            score: 0.0,
        };
        let mut rng = PCGRng::seed(0);
        let new_program = mutation(&program, &mut rng, 0.0);
        assert_eq!(new_program.program, program.program); // le programme ne doit pas changer
    }

    #[test]
    fn test_mutation1() {
        //test de la fonction mutation avec une proba de 1
        let program = Program {
            program: 0,
            score: 42.0,
        };
        let mut rng = PCGRng::seed(1);
        let mutated = mutation(&program, &mut rng, 1.0);
        assert_eq!(mutated.program, (1u64 << 60) - 1);
        assert_eq!(mutated.score, 0.0);
    }

    #[test]
    fn test_selection0() {
        //test de la fonction selection
        let population = vec![
            Program {
                program: 0b1010,
                score: 1.0,
            },
            Program {
                program: 0b1111,
                score: 20.0,
            },
            Program {
                program: 0b0000,
                score: 100.0,
            },
            Program {
                program: 0b0001,
                score: 10.0,
            },
        ];
        let selected = selection(&population, 0.5);
        assert_eq!(selected.len(), 2);
        assert_eq!(selected[0].score, 100.0);
        assert_eq!(selected[1].score, 20.0);
    }

    #[test]
    fn test_selection1() {
        //test unique selection
        let population = vec![
            Program {
                program: 0b1010,
                score: 1.0,
            },
            Program {
                program: 0b1111,
                score: 20.0,
            },
            Program {
                program: 0b0000,
                score: 100.0,
            },
            Program {
                program: 0b0001,
                score: 10.0,
            },
        ];
        let selected = selection(&population, 0.1);
        assert_eq!(selected.len(), 1); // on doit avoir selectionné un seul programme
        assert_eq!(selected[0].score, 100.0); // le programme sélectionné doit être celui avec le meilleur score
    }

    #[test]
    fn test_selection2() {
        //test selection vide
        let population: Vec<Program> = Vec::new();
        let selected = selection(&population, 0.5);
        assert!(selected.is_empty());
    }

    #[test]
    fn test_evaluation1() {
        //rapporte au moins un point
        let program = Program {
            program: 0b1010,
            score: 0.0,
        };
        let mut rng = PCGRng::seed(0);
        let mut env = CartPole::default();
        let score = evaluation(&program, &mut env, &mut rng, 3);
        assert!(score >= 1.0);
    }

    #[test]
    fn test_evaluation2() {
        //evaluation reproductible
        let program = Program {
            program: 0b1010,
            score: 0.0,
        };
        let mut env1 = CartPole::default();
        let mut env2 = CartPole::default();
        let mut rng1 = PCGRng::seed(0);
        let mut rng2 = PCGRng::seed(0);
        let score1 = evaluation(&program, &mut env1, &mut rng1, 3);
        let score2 = evaluation(&program, &mut env2, &mut rng2, 3);
        assert_eq!(score1, score2);
    }

    #[test]
    fn test_evaluation3() {
        //evaluation avec 0 episode
        let program = Program {
            program: 0b1010,
            score: 0.0,
        };
        let mut rng = PCGRng::seed(0);
        let mut env = CartPole::default();
        let score = evaluation(&program, &mut env, &mut rng, 0);
        assert_eq!(score, 0.0);
    }
}

#[cfg(test)]
mod test_training {
    use super::*;

    #[test]
    fn test_training() {
        //entrainement avec population à 0
        let config = LgpConfig {
            population_size: 0,
            generations: 5,
            mutation_rate: 0.1,
            selection_rate: 0.5,
            nb_episode: 3,
            seed: 0,
        };
        let mut env = crate::cartpole::CartPole::default();
        let best = training(&config, &mut env);
        assert_eq!(best.score, Score::NEG_INFINITY);
    }
}
