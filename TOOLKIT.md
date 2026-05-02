# 🦀 Prompt-Powered Kickstart: Getting Started with Rust

**Moringa AI Capstone Project | April 2026**
**Technology: Rust Programming Language**
**Author: Moringa School Student**

---

## 1. Title & Objective

### What technology did I choose?
**Rust** — a systems programming language focused on safety, speed, and concurrency without a garbage collector.

### Why did I choose it?
Rust has consistently ranked as the **most loved programming language** on Stack Overflow's annual developer survey for nearly a decade. It's used in production at Mozilla, Microsoft, Amazon, and Cloudflare. Critically for this capstone, Rust is NOT Python, Java, or JavaScript — making it a genuinely fresh learning challenge.

I was also drawn to Rust because of its appearance in two previous Moringa capstones (`rust_warp_mvp` and `rust-bitcoin-wallet-toolkit`), which showed that Rust can power both web APIs and financial tools.

### What is the end goal?
Build a **Rust Greeter Toolkit** — a command-line program that:
- Greets users in 5 languages using a `struct` and `HashMap`
- Demonstrates iterators, pattern matching, and ownership (Rust's signature concept)
- Includes 4 passing unit tests
- Compiles cleanly with `cargo build` and runs with `cargo run`

---

## 2. Quick Summary of Rust

**What is it?**
Rust is a compiled, statically-typed systems programming language created by Mozilla Research (first stable release: 2015). It compiles to native machine code — no virtual machine, no runtime, no garbage collector.

**Where is it used?**
- Operating systems (parts of Windows, Linux kernel modules)
- WebAssembly (Figma's renderer is written in Rust)
- Blockchain (Solana is built in Rust)
- CLI tools (ripgrep, exa, bat)
- Embedded systems and IoT

**One real-world example:**
Discord rewrote their message caching service from Go to Rust and reduced **median latency from ~10ms to <1ms** while cutting CPU usage significantly.

**Core selling point — The Borrow Checker:**
Rust's compiler enforces memory safety rules at compile time. This means no null pointer dereferences, no use-after-free bugs, and no data races — without needing garbage collection.

---

## 3. System Requirements

| Requirement | Details |
|---|---|
| **OS** | Linux, macOS, or Windows (WSL2 recommended on Windows) |
| **Architecture** | x86_64 or ARM64 |
| **Disk space** | ~500 MB for toolchain |
| **Editor** | VS Code with `rust-analyzer` extension (recommended) |
| **Terminal** | Any (bash, zsh, PowerShell) |

**No prior Rust knowledge required.** Basic familiarity with any programming language is sufficient.

---

## 4. Installation & Setup Instructions

### Step 1: Install Rust via rustup (recommended)

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Follow the on-screen prompts (choose option 1 — default install). Then reload your shell:

```bash
source $HOME/.cargo/env
```

### Step 2: Verify the installation

```bash
rustc --version
# Expected: rustc 1.75.0 (or later)

cargo --version
# Expected: cargo 1.75.0 (or later)
```

### Step 3: Create your project

```bash
cargo new rust_greeter_toolkit
cd rust_greeter_toolkit
```

Cargo (Rust's build tool and package manager) creates:

```
rust_greeter_toolkit/
├── Cargo.toml    ← project metadata
└── src/
    └── main.rs   ← your code goes here
```

### Step 4: Edit `Cargo.toml`

Open `Cargo.toml` and confirm it looks like:

```toml
[package]
name = "rust_greeter"
version = "0.1.0"
edition = "2021"

[dependencies]
# No external dependencies needed for this project
```

Rust's standard library (`std`) provides everything we use — `HashMap`, `Vec`, `String`, iterators, and I/O.

### Step 5: Install VS Code extension (optional but helpful)

```
ext install rust-lang.rust-analyzer
```

`rust-analyzer` gives you inline type hints, auto-complete, and real-time error highlighting.

---

## 5. Minimal Working Example

### What the program does

The `rust_greeter` binary:
1. Prints a banner header
2. Creates a `Greeter` struct loaded with 5 language-specific greetings stored in a `HashMap`
3. Iterates over a list of names paired with languages and prints a greeting for each
4. Demonstrates iterator chaining (doubling a vector of numbers)
5. Uses `match` pattern matching to convert a numeric score to a letter grade
6. Runs 4 unit tests when invoked with `cargo test`

### Full source code — `src/main.rs`

```rust
// ============================================================
// Rust Greeter Toolkit - Beginner's Hello World
// Moringa AI Capstone Project | April 2026
// ============================================================

use std::collections::HashMap;

/// A simple struct to hold greeting configuration
struct Greeter {
    language: String,
    greetings: HashMap<String, String>,
}

impl Greeter {
    /// Create a new Greeter with multi-language support
    fn new(language: &str) -> Greeter {
        let mut greetings = HashMap::new();

        // Populate greetings in multiple languages
        greetings.insert("english".to_string(), "Hello".to_string());
        greetings.insert("swahili".to_string(), "Habari".to_string());
        greetings.insert("french".to_string(), "Bonjour".to_string());
        greetings.insert("spanish".to_string(), "Hola".to_string());
        greetings.insert("german".to_string(),  "Hallo".to_string());

        Greeter {
            language: language.to_lowercase(),
            greetings,
        }
    }

    /// Generate a greeting for a given name
    fn greet(&self, name: &str) -> String {
        let word = self
            .greetings
            .get(&self.language)
            .map(|s| s.as_str())
            .unwrap_or("Hello"); // Default fallback if language not found

        format!("{}, {}! Welcome to Rust 🦀", word, name)
    }

    /// List all supported languages (sorted)
    fn supported_languages(&self) -> Vec<String> {
        let mut langs: Vec<String> = self.greetings.keys().cloned().collect();
        langs.sort();
        langs
    }
}

fn main() {
    println!("======================================");
    println!("   🦀 Rust Greeter Toolkit v1.0.0");
    println!("   Moringa AI Capstone — April 2026");
    println!("======================================\n");

    // Show supported languages
    let temp = Greeter::new("english");
    println!(
        "Supported languages: {}\n",
        temp.supported_languages().join(", ")
    );

    // Demonstrate greetings in all languages
    println!("--- Greeting Demo (all languages) ---");
    let names = vec!["Amara", "Wanjiru", "Carlos", "Sophie", "Klaus"];
    let langs = vec!["english", "swahili", "spanish", "french", "german"];
    for (name, lang) in names.iter().zip(langs.iter()) {
        let greeter = Greeter::new(lang);
        println!("  {}", greeter.greet(name));
    }

    // Demonstrate Rust's iterators — a core concept
    println!("\n--- Rust Concepts Demo ---");
    let numbers = vec![1, 2, 3, 4, 5];
    let doubled: Vec<i32> = numbers.iter().map(|x| x * 2).collect();
    println!("Original : {:?}", numbers);
    println!("Doubled  : {:?}", doubled);

    // Pattern matching — idiomatic Rust
    let score = 87;
    let grade = match score {
        90..=100 => "A",
        80..=89  => "B",
        70..=79  => "C",
        60..=69  => "D",
        _        => "F",
    };
    println!("\nScore {} → Grade: {}", score, grade);
    println!("\n🎓 Done! You just ran your first Rust program.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_english_greeting() {
        let g = Greeter::new("english");
        assert!(g.greet("Alice").contains("Hello, Alice"));
    }

    #[test]
    fn test_swahili_greeting() {
        let g = Greeter::new("swahili");
        assert!(g.greet("Wanjiru").contains("Habari, Wanjiru"));
    }

    #[test]
    fn test_unknown_language_fallback() {
        let g = Greeter::new("klingon");
        assert!(g.greet("Spock").contains("Hello, Spock"));
    }

    #[test]
    fn test_supported_languages_count() {
        let g = Greeter::new("english");
        assert_eq!(g.supported_languages().len(), 5);
    }
}
```

### How to run

```bash
cargo run
```

### Expected output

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

### How to run tests

```bash
cargo test
```

```
running 4 tests
test tests::test_english_greeting ... ok
test tests::test_supported_languages_count ... ok
test tests::test_swahili_greeting ... ok
test tests::test_unknown_language_fallback ... ok

test result: ok. 4 passed; 0 failed; 0 ignored
```

---

## 6. AI Prompt Journal

This section documents every prompt used during learning, mapped to the project outcomes they produced.

---

### Prompt 1 — Getting the big picture

**Prompt used:**
> "I'm a beginner developer who knows Python. Explain what Rust is, why it exists, and how it's different from Python. Keep it simple and practical."

**AI response summary:**
Claude explained that Rust is a compiled language (unlike Python's interpreted nature) that gives you C-level speed without C's memory bugs. The key insight was the "borrow checker" — Rust's compiler tracks who owns each piece of data and prevents common bugs at compile time. The analogy used: "Python trusts you with scissors; Rust insists on safety scissors — more rules upfront, zero injuries later."

**Evaluation:** ⭐⭐⭐⭐⭐ — Extremely helpful. The Python comparison made the mental model immediately accessible. I didn't need to read the docs to understand the value proposition.

---

### Prompt 2 — Setting up the project

**Prompt used:**
> "Walk me through installing Rust on Ubuntu Linux and creating my first Cargo project. Show me the exact terminal commands and explain what each tool does."

**AI response summary:**
Claude provided the `rustup` install command, explained that `rustc` is the compiler and `cargo` is the build tool + package manager (similar to `pip` + `venv` + `setuptools` combined). It also explained the generated `Cargo.toml` file format.

**Evaluation:** ⭐⭐⭐⭐⭐ — Step-by-step instructions worked first try. The comparison to pip was a helpful bridge.

---

### Prompt 3 — Understanding structs and impl

**Prompt used:**
> "In Rust, how do structs and impl blocks work? Show me a simple example using a struct that stores a name and has a method to greet someone. Compare it to Python classes."

**AI response summary:**
Claude showed that a Rust `struct` is like a Python class's `__init__` data, and `impl StructName { }` is where you write methods — separated by design for clarity. The `&self` parameter is analogous to Python's `self`. Key distinction: Rust has no inheritance, favoring composition instead.

**Evaluation:** ⭐⭐⭐⭐ — Very clear. I immediately applied this to build my `Greeter` struct. Docking one star because the explanation of `&self` vs `self` vs `&mut self` needed a follow-up prompt to fully understand.

---

### Prompt 4 — Ownership and borrowing (the hard part)

**Prompt used:**
> "Rust ownership confuses me. What is 'borrowing' and why does the compiler complain when I try to use a variable after moving it? Give me a minimal code example that would cause an ownership error and explain how to fix it."

**AI response summary:**
Claude produced a classic ownership error — assigning a `String` to a new variable and then printing the original — and showed that the fix is either to `.clone()` the data or pass a reference (`&`). The key insight: when you assign a non-Copy type, Rust "moves" ownership. Primitive types like `i32` are `Copy` and don't have this issue.

**Evaluation:** ⭐⭐⭐⭐⭐ — This was the single most valuable prompt of the project. Understanding ownership unlocked the rest of the Rust mental model.

---

### Prompt 5 — HashMap usage

**Prompt used:**
> "Show me how to use a HashMap in Rust to store key-value pairs of language names to greeting words. How do I insert, retrieve, and handle a missing key gracefully?"

**AI response summary:**
Claude demonstrated `HashMap::new()`, `.insert()`, `.get()` (which returns `Option<&V>`), and the `.unwrap_or()` method for providing a default value. The `Option` type — representing "value or nothing" — was introduced as Rust's safe alternative to `null`.

**Evaluation:** ⭐⭐⭐⭐⭐ — The `Option` explanation clicked immediately. I used exactly this pattern in `Greeter::greet()`.

---

### Prompt 6 — Writing unit tests

**Prompt used:**
> "How do I write unit tests in Rust? Show me the syntax for a test module, how to assert equality, and how to run only the tests."

**AI response summary:**
Claude showed the `#[cfg(test)]` attribute that tells the compiler to only compile the test module during `cargo test`. Macros like `assert!()`, `assert_eq!()`, and `assert_ne!()` work similarly to Python's `assert` keyword but give better error messages on failure.

**Evaluation:** ⭐⭐⭐⭐ — The syntax felt natural coming from Python's `unittest`. Writing the 4 tests reinforced my understanding of the `Greeter` struct's behavior.

---

### Prompt 7 — Fixing a compiler warning

**Prompt used:**
> "Rust gave me this warning: `unused imports: Write, self` in my `use std::io::{self, Write};` line. What does this mean and how do I fix it?"

**AI response summary:**
Claude explained that Rust's compiler issues warnings for unused imports to keep code clean. Since I removed the `stdin().read_line()` code in the final version, those imports became unnecessary. The fix: remove `{self, Write}` and just write `use std::io;` — or remove the entire import if I'm not using I/O.

**Evaluation:** ⭐⭐⭐⭐ — Quick, accurate fix. The broader lesson: Rust treats compiler warnings very seriously — `cargo clippy` (the linter) can even turn warnings into errors.

---

## 7. Common Issues & Fixes

### Issue 1: `command not found: cargo` after install

**Symptom:**
```
bash: cargo: command not found
```

**Cause:** The `$HOME/.cargo/bin` path was not added to `$PATH` yet.

**Fix:**
```bash
source $HOME/.cargo/env
# Or add to your ~/.bashrc or ~/.zshrc:
echo 'source "$HOME/.cargo/env"' >> ~/.bashrc
source ~/.bashrc
```

---

### Issue 2: Ownership error — "value used after move"

**Symptom:**
```
error[E0382]: borrow of moved value: `name`
```

**Cause:** You assigned a `String` to another variable (which moves ownership) and then tried to use the original.

**Fix — Option A: Borrow with `&`**
```rust
let name = String::from("Alice");
let also_name = &name;  // borrow, not move
println!("{} and {}", name, also_name);
```

**Fix — Option B: Clone**
```rust
let name = String::from("Alice");
let also_name = name.clone();
println!("{} and {}", name, also_name);
```

---

### Issue 3: Mismatched types — `&str` vs `String`

**Symptom:**
```
error[E0308]: mismatched types: expected `String`, found `&str`
```

**Cause:** Rust distinguishes between `String` (heap-allocated, owned) and `&str` (borrowed string slice). String literals like `"hello"` are `&str` by default.

**Fix:**
```rust
// Add .to_string() to convert &str to String
let my_string: String = "hello".to_string();
// Or use String::from()
let my_string: String = String::from("hello");
```

---

### Issue 4: `cargo run` hangs waiting for input

**Symptom:** Program appears to freeze after printing the banner.

**Cause:** If you kept `stdin().read_line()` in your code, the program is waiting for keyboard input — it hasn't crashed.

**Fix:** Type your name and press Enter, or remove the `read_line()` call if you don't want interactive input.

---

### Issue 5: `unused variable` warning

**Symptom:**
```
warning: unused variable: `x`
```

**Fix:** Prefix unused variables with `_` to silence the warning:
```rust
let _unused = some_value;  // no warning
```

---

## 8. References

### Official Documentation
- **The Rust Book** (free, official): https://doc.rust-lang.org/book/
- **Rust by Example**: https://doc.rust-lang.org/rust-by-example/
- **std::collections::HashMap**: https://doc.rust-lang.org/std/collections/struct.HashMap.html
- **Cargo Guide**: https://doc.cargo.rs/guide/

### Recommended for Beginners
- **Rustlings** (hands-on exercises): https://github.com/rust-lang/rustlings
- **Exercism Rust Track**: https://exercism.org/tracks/rust
- **Rust Playground** (browser REPL, no install): https://play.rust-lang.org/

### Related Moringa Capstone Projects
- Rust + Warp web server: https://github.com/sheringugi/rust_warp_mvp
- Rust Bitcoin wallet: https://github.com/wandiamugo/rust-bitcoin-wallet-toolkit

### Stack Overflow Tags
- https://stackoverflow.com/questions/tagged/rust

---

## Appendix: Key Rust Concepts Reference

| Concept | Rust | Python Equivalent |
|---|---|---|
| String type | `String` / `&str` | `str` |
| List | `Vec<T>` | `list` |
| Key-value store | `HashMap<K,V>` | `dict` |
| Nullable value | `Option<T>` | `None` |
| Error handling | `Result<T, E>` | `try/except` |
| Class | `struct` + `impl` | `class` |
| Loops | `for x in iter` | `for x in iterable` |
| Null safety | Compiler-enforced | Runtime (NoneType errors possible) |
| Package manager | Cargo | pip |
| Test runner | `cargo test` | `pytest` |

---

*Document generated with GenAI assistance (Claude, Anthropic) — Moringa School AI Capstone, April 2026*
