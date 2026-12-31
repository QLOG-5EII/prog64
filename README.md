# Linear Genetic Programming

A Rust workspace for evolving linear genetic programs (LGPs). The current
training executable uses the CartPole environment and aims to evolve
controllers that reach the environment's 500-step maximum episode score.

> **Project status:** Mountain Car is a required target for the project, but it
> is not implemented yet. The environment currently available is CartPole.

## Current features

- Single-threaded population evaluation and evolution.
- Register-based programs with a configurable instruction set and program size.
- Tournament and top-proportion parent selection strategies.
- Single-bit, per-bit-rate, and bit-flip-plus-length mutation strategies.
- Seeded PCG random number generation; an integration test checks repeatability
  for runs using the same seed.
- JSON save/load for programs and populations, plus human-readable program
  export.
- MIT license.

Training parameters are currently set in `lgp/src/main.rs`; instruction-set and
program-size constants are in `lgp/src/program/config.rs`.

## Workspace layout

```text
env/
└── src/
    ├── lib.rs          # Environment trait and score/state types
    ├── cartpole.rs     # CartPole environment
    └── pcgrng.rs       # PCG random number generator
lgp/
├── src/
│   ├── main.rs         # Training entry point and configuration
│   ├── population.rs   # Population evaluation and reproduction
│   ├── selection.rs    # Parent selection strategies
│   ├── mutation.rs     # Mutation strategies
│   └── program/        # Program representation, instruction handling, execution
└── tests/              # Integration tests
```

Unit tests are colocated with the Rust modules. Integration tests are in
`lgp/tests/`.

## Run

From the workspace root:

```bash
cargo run -p prog64
```

The current executable uses a fixed seed and training configuration. It writes
the best program from the final generation to `best_cartpole.lgp`.

## Test and format

```bash
cargo test --workspace
cargo fmt --all -- --check
```

GitHub Actions runs formatting and tests on pushes and pull requests. The
workflow also runs Clippy, but currently allows Clippy failures without failing
the workflow.

## Rust documentation

API documentation is still in progress. Generate and open the current docs with:

```bash
cargo doc --workspace --open
```

## Coverage

Install `cargo-llvm-cov`, then generate an HTML coverage report:

```bash
cargo llvm-cov --workspace --html
```

## License

This project is distributed under the MIT License; see [LICENSE](LICENSE).
