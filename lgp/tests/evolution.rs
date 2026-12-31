use env::{cartpole::CartPole, pcgrng::PCGRng};
use prog64::{mutation::BitFlipRate, population::Population, selection::TopProportionSelection};

#[test]
fn complete_evolution_cycle() {
    let mut rng = PCGRng::seed(42);
    let mut env = CartPole::default();

    let population_size = 20;
    let elite_size = 4;

    let mut population = Population::new(
        population_size,
        elite_size,
        TopProportionSelection { p: 0.5 },
        BitFlipRate { p: 0.01 },
        &mut rng,
    );

    assert_eq!(population.programs().len(), population_size);

    let scores = population.evaluate(&mut env, &mut rng);

    assert_eq!(scores.len(), population_size);
    assert!(scores.iter().all(|score| score.is_finite()));

    population.reproduce(&scores, &mut rng);

    assert_eq!(population.programs().len(), population_size);
    assert_eq!(population.population_size(), population_size);
}
