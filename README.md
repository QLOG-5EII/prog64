# Linear Genetic Programming

A LGP motor on Cart Pole problem. Goal is to evolve programs that reach 500 points in fitness.

* A register-based programs (every register is addressable)
* Generic instruction set architecture: Opcode, Dst, Operand1, Operand2
* Generic trait for Mutation strategy and Selection strategy

## Project structure
```
env/src/
├── lib.rs          # Environment trait, Score and State type aliases
├── cartpole.rs     # CartPole environment implementation
└── pcgrng.rs       # PCG random number generator
lgp/src/
├── main.rs              # Entry point: configures and runs the evolution
├── population.rs        # Population management, evaluation loop, reproduction
├── selection.rs         # Parent selection strategies (Tournament, TopProportion)
├── mutation.rs          # Mutation strategies (SingleBitFlip, BitFlipRate, BitFlipAndLength)
└── program/
    ├── mod.rs           # Re-exports public types
    ├── config.rs        # Bit-layout constants and compile-time assertions
    ├── instruction.rs   # Instruction encoding/decoding, OpCode and Operand types
    ├── interpreter.rs   # Register-based execution of decoded instructions
    └── program.rs       # Program type: genome (u64), random generation, mutation


```

## Configuration
- Instruction set architecture: modify in ./lgp/src/program/config.rs
- Mutation strategy and Selection Strategy: ./lgp/src/main.rs . Respect the function declaration.


## TODO
- Unit tests
- Documentation
- Verbose flag instead of dumping string like now
- Update readme


- Random bit flip is seem good (converge since gen 6)
- random bit flip and mutate length is so bad (only 6 progs hit 500 points at the end)


## Example commands
* To run the project:
```bash
cargo run

# OR
cargo run --manifest-path lgp/Cargo.toml


#OR Run and log
cargo run -q > log.txt 2>&1

```

* Example output: see ./log.txt


## Documentation
- Documentation in Rust is written as. Example: 
```rust
//! population.rs : Represent population

impl Program {
    /// Generates a random program with length in `1..=PROGRAM_LEN`.
    ///
    /// # Examples
    ///
    /// ```
    /// // Example doctest (runs with `cargo test`)
    /// ```
    pub fn generate_random_program(rng: &mut impl Rng) -> Program {
        // ...
    }
}

```
- Create document by running:
```bash
cargo doc
```
- The document will be generated at ./target/doc/env/index.html

## Coverage report
```bash
cargo llvm-cov --html

#Then open the generated report:

xdg-open target/llvm-cov/html/index.html
```

Before commit, please format the code
```
cargo fmt
```

## Features
* Single-threaded training
* Documented and maintainable
* Unit and integration tests in lgp/src/tests
* Continuous integration, git hooks for code formatting, file name convention, automatic tests
* Load and save LGP with json serde in binary and readable format
* Parametable program size and instruction set