use env::{Environment, cartpole::CartPole, pcgrng::PCGRng};
use crate::interpreteur::{INSTRUCTION_SIZE};

//mutation d'un programme de 64bits
//mettre à 1 les bits a muté quand la val aleatoire est inferieur à la proba
pub fn mutate_programme(programme: u64, proba: f32, rng: &mut PCGRng) -> u64 {
    let mut masque: u64 = 0;

    for i in 0..INSTRUCTION_SIZE {
        let val_aleatoire = rng.next_u32() as f32 / (u32::MAX as f32);

        if val_aleatoire < proba {
            masque |= 1u64 << i;
        }
    }

    programme ^ masque
}

// population à muter à partir de la selection
pub fn nouvelle_population(selection: &[u64],taille: usize,proba: f32,rng: &mut PCGRng,) -> Vec<u64> {

    assert!(!selection.is_empty(), "La liste des selections est vide");
    let mut population = selection.to_vec();

    while population.len() < taille {

        let index = (rng.next_u32() as usize) % selection.len(); //selection du prog à muter
        let programme = selection[index];
        let programme_mute = mutate_programme(programme, proba, rng);
        population.push(programme_mute);
    }

    population
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mutation_proba_zero() {
        //ne rien muter
        let mut rng = PCGRng::seed(42);
        let programme = 0b10101010;

        let resultat = mutate_programme(programme, 0.0, &mut rng);

        assert_eq!(resultat, programme);
    }

    #[test]
    fn test_mutation_proba_un() {
        //muter tous les bits
        let mut rng = PCGRng::seed(42);
        let programme = 0b10101010;

        let resultat = mutate_programme(programme, 1.0, &mut rng);

        let masque = (1u64 << INSTRUCTION_SIZE) - 1;

        assert_eq!(resultat, programme ^ masque);
    }

    #[test]
    fn test_conservation_selection() {
        let mut rng = PCGRng::seed(42);

        let survivants = vec![0b1010, 0b1100];

        let population = nouvelle_population(&survivants, 4, 0.0, &mut rng );

        // Verif selection
        assert_eq!(&population[..survivants.len()], &survivants);
    }

    #[test]
    fn test_taille_population() {
        let mut rng = PCGRng::seed(42);

        let survivants = vec![0b1010, 0b1100];

        let population = nouvelle_population(&survivants, 10, 0.1, &mut rng );

        // verif taille population
        assert_eq!(population.len(), 10);
    }

}
