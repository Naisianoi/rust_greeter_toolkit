// ============================================================
// Rust Greeter Toolkit - Beginner's Hello World
// Moringa AI Capstone Project | April 2026
// ============================================================

use std::collections::HashMap;
use std::io::{self, Write};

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
        greetings.insert("german".to_string(), "Hallo".to_string());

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
            .unwrap_or("Hello"); // Default fallback

        format!("{}, {}! Welcome to Rust 🦀", word, name)
    }

    /// List all supported languages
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

    // Demonstrate Rust's ownership & iterators — a core concept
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

// ============================================================
// Unit Tests — `cargo test` to run
// ============================================================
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
