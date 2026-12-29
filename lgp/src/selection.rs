//retourne une suite de vecteur contenant les indices des meilleurs programmes

pub fn select_best(result_eval: &[f32], nb_selection: usize) -> Vec<usize> {
    let mut indices: Vec<usize> = (0..result_eval.len()).collect();

    indices.sort_by(|&a, &b| result_eval[b].total_cmp(&result_eval[a]));

    indices.into_iter().take(nb_selection).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_select_best() {
        let result_eval = vec![120.0, 85.0, 150.0, 65.0, 110.0];

        let meilleurs = select_best(&result_eval, 3);

        assert_eq!(meilleurs.len(), 3);
        assert_eq!(meilleurs, vec![2, 0, 4]);

        println!("Indices des meilleurs individus : {:?}", meilleurs);

        for &indice in &meilleurs {
            println!("Individu {} : score = {}", indice, result_eval[indice]);
        }
    }
}
