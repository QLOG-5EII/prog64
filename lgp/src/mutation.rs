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
        let random_sample = (rng.next_u32() as f64) / (u32::MAX as f64);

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
    // generates a random population
    fn test_random_population() {
        let mut rng = PCGRng::seed(9999999);
        let population = random_population(20, &mut rng);

        for (index, program) in population.iter().enumerate() {
            println!("#{} \t Program {program}", index + 1);
        }

        assert!(population.len() > 0);
    }

    #[test]
    // checks if the random population has the requested size
    fn test_random_population_size() {
        let mut rng = PCGRng::seed(1);
        let population = random_population(84, &mut rng);

        assert_eq!(population.len(), 84);
    }

    #[test]
    // checks if equal seeds generate equal random populations
    fn test_random_population_reproducibility() {
        let mut rng_a = PCGRng::seed(17);
        let mut rng_b = PCGRng::seed(17);

        let population_a = random_population(10, &mut rng_a);
        let population_b = random_population(10, &mut rng_b);

        assert_eq!(population_a, population_b);
    }

    #[test]
    // mutates a bit stream
    fn test_mutate_bits() {
        let mut rng = &mut PCGRng::seed(9999999);
        let bit_stream: u64 = 0x0000_0000_0000_0000;

        let mutated_bit_stream = mutate_bits(bit_stream, 0.2, &mut rng);

        println!("ORIGINAL: {:#066b} ({bit_stream})", bit_stream);
        println!("MUTATION: {:#066b} ({mutated_bit_stream})", mutated_bit_stream);
    }

    #[test]
    // checks if a 0% mutation rate preserves the original program
    fn test_no_mutation() {
        let mut rng = PCGRng::seed(7);
        let program = 0x0123456789ABCDEF;

        assert_eq!(mutate_bits(program, 0.0, &mut rng), program);
    }

    #[test]
    fn test_mutate_population() {
        let base_population = vec![0];
        let mut rng = PCGRng::seed(17082004);

        let mutated_population = mutate_population(&base_population, 10, 0.3, &mut rng);

        for (index, program) in mutated_population.iter().enumerate() {
            println!("#{} \t Program {:#066b} ({program})", index + 1, program);
        }
    }

    #[test]
    // checks if equal seeds generate equal mutated populations
    fn test_mutate_population_reproducibility() {
        let base_population = vec![1, 2, 3];

        let mut rng_a = PCGRng::seed(123);
        let mut rng_b = PCGRng::seed(123);
        
        let mutated_population_a = mutate_population(&base_population, 2, 0.3, &mut rng_a);
        let mutated_population_b = mutate_population(&base_population, 2, 0.3, &mut rng_b);

        assert_eq!(mutated_population_a, mutated_population_b);
    }

    #[test]
    // checks if mutating the population reaches the target population size
    fn test_mutate_population_target_population_size_output() {
        let mut rng = PCGRng::seed(3);
        let base_population = vec![1, 2, 3];

        let mutated_population = mutate_population(&base_population, 9, 0.5, &mut rng);

        assert_eq!(mutated_population.len(), 9);
    }

    #[test]
    // checks if mutating the population preserves the original programs
    fn test_mutated_population_original_programs_preserved() {
        let mut rng = PCGRng::seed(3);
        let base_population = vec![1, 2, 3, 4, 5, 6, 7];

        let mutated_population = mutate_population(&base_population, 14, 0.5, &mut rng);

        assert_eq!(&mutated_population[0..7], &base_population[..]);
    }
}