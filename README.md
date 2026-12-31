# Reinforcement Learning with Genetic Programming

## Description & How to use

This repo contains a Rust project on reinforcement learning. Using linear genetic programming, the program trains a model to solve the CartPole problem of the [Gymnasium API standard](https://gymnasium.farama.org/environments/classic_control/cart_pole/).

This project was made for the Software Quality course at INSA Rennes.

To run the project, just execute

```
cargo run
```

Integration tests may be executed using

```
cargo test --test integration_tests
```

## Authors

- Rayat-AlDine Guigma
- João Pedro Cavalcante Albuquerque Costa

## Cargo commands & Hooks

The project documentation may be generated and visualized in the browser using

```
cargo doc --open
```

The project code can also be automatically formatted using
```
cargo fmt --all
```

Finally, pre-commit hooks may be used with
```
git config core.hooksPath hooks
```

## GitHub Actions

There is also a GitHub Actions workflow that automatically executes unit tests at every `git push`.



Mise en place d'un workflow GitHub Actions permettant d'exécuter automatiquement les tests unitaires à chaque push.
