use env::pcgrng::PCGRng;
use prog64::{
    mutation::BitFlipRate, population::Population, program::Program,
    selection::TopProportionSelection,
};

#[test]
fn best_programs_survive_reproduction_unchanged() {
    let mut rng = PCGRng::seed(42);

    let population_size = 10;
    let elite_size = 2;

    let mut population = Population::new(
        population_size,
        elite_size,
        TopProportionSelection { p: 0.5 },
        BitFlipRate { p: 1.0 },
        &mut rng,
    );

    let mut scores = vec![0.0; population_size];
    scores[3] = 100.0;
    scores[7] = 200.0;

    let mut expected_elites = vec![population.programs()[7], population.programs()[3]];

    population.reproduce(&scores, &mut rng);

    assert_eq!(
        &population.programs()[..elite_size],
        expected_elites.as_slice()
    );
}
