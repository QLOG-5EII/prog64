use env::{Environment, cartpole::CartPole, pcgrng::PCGRng};
mod evaluation;
mod execution;
mod instruction;
mod interpreteur;
use crate::evaluation::evaluate_episode;
fn main() {
    /*
    let seed = 1;
    let mut rng = PCGRng::seed(seed);
    let mut env = CartPole::default();


    loop {
        let action = (rng.next_u32() % 4) as f32;
        let (_, reward, done) = env.step(action, &mut rng);

        total_reward += reward;
        if done {
            break;
        }
    }

    println!("Total reward: {}", total_reward)  */

    //evaluation comment choisir l'action
    //definir le nombre  max d'étape  facultatif ?
    /*
    let a :f32 = 1e-12;
    let b = a.ln();
    println!("reseult {}", b);
    let c= 15.3/a;
    println!("reseult {}", c); */

    let program: u64 = 869587;
    let mut total_reward;
    let mut env: CartPole = CartPole::default();
    total_reward = evaluate_episode(program, &mut env);
    println!("Total reward: {}", total_reward);
    println!("*******************Fin EXECUTION ***************************");
    total_reward = evaluate_episode(program, &mut env);
    let program: u64 = 8695799987;
    println!("Total reward: {}", total_reward);

    /*/
    let mut rng = PCGRng::seed(8);
    let nombre = rng.next_u32();
    println!("{}", nombre);

    let nb = u32::MAX ;
    println!("{}", nb);

    let na = rng.next_u32() % 20 ;
    println!("{}", na);
    */
}
//test hooks de formatage de code
