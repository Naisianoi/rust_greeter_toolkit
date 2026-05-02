# 🦀 Rust Greeter Toolkit

**Moringa School AI Capstone Project — April 2026**

A beginner-friendly Rust project that demonstrates core language concepts through a multi-language greeting program.

## Features

- Multi-language greetings (English, Swahili, French, Spanish, German)
- Struct with methods (`impl` block)
- `HashMap` for key-value storage
- Iterator chaining with `.map()` and `.collect()`
- Pattern matching with `match`
- Unit tests with `#[cfg(test)]`

## Requirements

- Rust 1.70+ and Cargo ([install via rustup.rs](https://rustup.rs))

## Run

```bash
git clone https://github.com/<your-username>/rust_greeter_toolkit
cd rust_greeter_toolkit
cargo run
```

## Test

```bash
cargo test
```

## Expected Output

```
======================================
   🦀 Rust Greeter Toolkit v1.0.0
   Moringa AI Capstone — April 2026
======================================

Supported languages: english, french, german, spanish, swahili

--- Greeting Demo (all languages) ---
  Hello, Amara! Welcome to Rust 🦀
  Habari, Wanjiru! Welcome to Rust 🦀
  Hola, Carlos! Welcome to Rust 🦀
  Bonjour, Sophie! Welcome to Rust 🦀
  Hallo, Klaus! Welcome to Rust 🦀

--- Rust Concepts Demo ---
Original : [1, 2, 3, 4, 5]
Doubled  : [2, 4, 6, 8, 10]

Score 87 → Grade: B

🎓 Done! You just ran your first Rust program.
```

## Project Structure

```
rust_greeter_toolkit/
├── Cargo.toml        # Project manifest & metadata
├── README.md         # This file
└── src/
    └── main.rs       # All source code + unit tests
```

## Author

Moringa School Student — Built with GenAI assistance via Claude (Anthropic)
