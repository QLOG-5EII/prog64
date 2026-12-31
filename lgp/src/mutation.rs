use env::pcgrng::PCGRng;
use rand::Rng;

/// Generate a population of random programs
///
/// # Parameters
///
/// - `size`: population size
/// - `rng`: random number generator
///
/// # Return value
///
/// A `Vec<u64>` vector with `size` randomly-generated programs
pub fn random_population(size: usize, rng: &mut PCGRng) -> Vec<u64> {
    (0..size).map(|_| rng.next_u64()).collect()
}

/// Mutate a program by flipping every bit independently according to a
/// `mutation_rate` probability
///
/// # Parameters
///
/// - `program`: original program
/// - `mutation_rate`: mutation (bit-flipping) probability
/// - `rng`: random number generator
///
/// # Return value
///
/// A mutated version of the original program
fn mutate_bits(program: u64, mutation_rate: f64, rng: &mut PCGRng) -> u64 {
    let mut mutated_program = program;

    for bit in 0..64 {
        // samples a random number in the [0, 1) interval
        let random_sample = (rng.next_u32() as f64) / (u32::MAX as f64 + 1.0);

        // checks it with the mutation probability 
        if random_sample < mutation_rate {
            mutated_program ^= 1 << bit;          // mutates (flips) the corresponding bit
        }
    }

    mutated_program
}

/// Fills a base population with mutated programs until it has `target_population_size`
/// programs
/// 
/// All the elements in the original population are preserved
///
/// # Parameters
///
/// - `base_population`: population to be filled
/// - `target_population_size`: population size to be reached
/// - `mutation_rate`: mutation (bit-flipping) probability
/// - `rng`: random number generator
///
/// # Return value
///
/// A `Vec<u64>` vector whose length is `target_population_size` storing the original
/// population and mutated copies
pub fn mutate_population(base_population: &Vec<u64>, target_population_size: usize, mutation_rate: f64, rng: &mut PCGRng) -> Vec<u64> {
    let mut new_population: Vec<u64> = base_population.clone();

    while new_population.len() < target_population_size {
        // randomly picks a program of the original population to be mutated
        let original_program_index = (rng.next_u32() as usize) % base_population.len();
        let original_program = base_population[original_program_index];

        // mutates the picked program and adds it to the population
        new_population.push(mutate_bits(original_program, mutation_rate, rng));
    }

    new_population
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_random_population_size() {
        let mut rng = PCGRng::seed(1);
        let population = random_population(84, &mut rng);

        // checks if the random population has the requested size
        assert_eq!(population.len(), 84);
    }

    #[test]
    fn test_random_population_reproducibility() {
        let mut rng_a = PCGRng::seed(17);
        let mut rng_b = PCGRng::seed(17);

        let population_a = random_population(10, &mut rng_a);
        let population_b = random_population(10, &mut rng_b);

        // checks if equal seeds generate equal random populations
        assert_eq!(population_a, population_b);
    }

    #[test]
    fn test_mutation_no_bits_flipped() {
        let mut rng = PCGRng::seed(7);
        let program = 0x0123456789ABCDEF;

        // checks if a 0% mutation rate preserves the original program
        assert_eq!(mutate_bits(program, 0.0, &mut rng), program);
    }

    #[test]
    fn test_mutation_all_bits_flipped() {
        let mut rng = PCGRng::seed(7);
        let program = 0x0123456789ABCDEF;

        // checks if a 100% mutation rate flips every bit of the original program
        assert_eq!(mutate_bits(program, 1.0, &mut rng), !program);
    }

    #[test]
    fn test_mutated_population_original_programs_preserved() {
        let mut rng = PCGRng::seed(3);
        let base_population = vec![1, 2, 3];

        let new_population = mutate_population(&base_population, 9, 0.5, &mut rng);

        // checks if mutating the population preserves the original programs
        assert_eq!(&new_population[0..3], &base_population[..]);
    }

    #[test]
    fn test_mutate_population_target_population_size_output() {
        let mut rng = PCGRng::seed(3);
        let base_population = vec![1, 2, 3];

        let new_population = mutate_population(&base_population, 9, 0.5, &mut rng);

        // checks if mutating the population reaches the target population size
        assert_eq!(new_population.len(), 9);
    }

    #[test]
    fn test_mutate_population_is_reproducible() {
        let base_population = vec![1, 2, 3];

        let mut rng_a = PCGRng::seed(123);
        let mut rng_b = PCGRng::seed(123);
        
        let population_a = mutate_population(&base_population, 2, 0.3, &mut rng_a);
        let population_b = mutate_population(&base_population, 2, 0.3, &mut rng_b);

        // checks if equal seeds generate equal mutated populations
        assert_eq!(population_a, population_b);
    }
}