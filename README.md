# 64 bits is all you need

Projet de qualité logicielle (5EII) : entraînement par programmation génétique linéaire (LGP), en Rust, où chaque programme est encodé dans un `u64`.

## Fonctionnement

À chaque génération :

1. **Évaluation** : chaque programme joue plusieurs épisodes, son score est la récompense moyenne.
2. **Sélection** : les meilleurs programmes sont conservés.
3. **Mutation** : la population est complétée par des copies des survivants dont certains bits sont inversés.

## Encodage

Un programme contient 6 instructions de 10 bits (les 4 bits de poids fort sont inutilisés). La première instruction occupe les bits de poids faible.

| Bits | 9-8 | 7-6 | 5-3 | 2-0 |
|---|---|---|---|---|
| Champ | opération | destination | source 1 | source 2 |

- Opérations : `00` addition, `01` soustraction, `10` multiplication, `11` division (une division par zéro donne 1).
- Destination : registres `R0` à `R3`.
- Sources : `000` à `011` pour `R0` à `R3`, `100` à `111` pour les entrées `I0` à `I3`.

Les registres sont initialisés à 0 et le résultat du programme est lu dans `R0`.

## Environnement

**CartPole** : un chariot doit maintenir un bâton en équilibre. Une sortie positive pousse à droite, sinon à gauche. Un épisode dure au maximum 500 pas.

## Utilisation

Il faut [Rust](https://rustup.rs). Depuis le dossier du projet :

```bash
cargo run --release   # lance l'entraînement
cargo test            # lance les tests
```

## Paramètres

Ils se règlent dans la structure `LgpConfig`, dans le `main`.

| Paramètre | Rôle | Exemple |
|---|---|---|
| `population_size` | nombre de programmes | 100 |
| `generations` | nombre de générations | 50 |
| `mutation_rate` | probabilité d'inverser chaque bit | 0.01 |
| `selection_rate` | proportion de survivants | 0.5 |
| `nb_episode` | épisodes par évaluation | 10 |
| `seed` | graine du générateur aléatoire | 1 |

## Structure

| Fichier | Contenu |
|---|---|
| `lib.rs` | types communs et trait `Environment` |
| `decodeur.rs` | décodage des programmes |
| `interpreteur.rs` | exécution des instructions |
| `lgp.rs` | évaluation, sélection, mutation, entraînement |
| `cartpole.rs` | environnement CartPole |
| `pcgrng.rs` | générateur pseudo-aléatoire PCG32 |

## Fonctionnalités supplémentaires 

- Entraînement déterministe : deux entraînements avec la même graine et les mêmes paramètres retournent le même programme et le même score. Ce comportement est vérifié par un test d'intégration.
- Hyperparamètres configurables : les paramètres d'entraînement sont modifiables via la structure LgpConfig.


## Licence

MIT, voir le fichier [LICENSE](LICENSE).
