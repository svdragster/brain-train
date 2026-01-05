pub mod geography;
pub mod math;
pub mod placeholder;
pub mod vocabulary;

/// Represents a single quiz question
pub trait Quiz: Send + Sync {
    /// Unique identifier for this question (e.g., "geography_capital_germany")
    /// Used for tracking question-level history and spaced repetition
    fn id(&self) -> &str;

    /// The question text to display
    fn question(&self) -> &str;

    /// Available answer options (for multiple choice)
    fn options(&self) -> Vec<String>;

    /// Check if the given answer is correct
    fn check_answer(&self, answer: &str) -> bool;

    /// The category this quiz belongs to
    fn category(&self) -> &str;

    /// The correct answer (for displaying after answering)
    fn correct_answer(&self) -> &str;
}

/// A function that generates a new quiz instance
pub type QuizGenerator = fn() -> Box<dyn Quiz>;

/// Registry entry with key, display name, and generator
struct RegistryEntry {
    key: String,
    display_name: String,
    generator: QuizGenerator,
}

/// Registry of available quiz generators
pub struct QuizRegistry {
    entries: Vec<RegistryEntry>,
}

impl QuizRegistry {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// Register a quiz generator with key and display name
    pub fn register(
        &mut self,
        key: impl Into<String>,
        display_name: impl Into<String>,
        generator: QuizGenerator,
    ) {
        self.entries.push(RegistryEntry {
            key: key.into(),
            display_name: display_name.into(),
            generator,
        });
    }

    /// Get a random quiz from the registry
    pub fn random_quiz(&self) -> Option<Box<dyn Quiz>> {
        if self.entries.is_empty() {
            return None;
        }
        let idx = rand_index(self.entries.len());
        Some((self.entries[idx].generator)())
    }

    /// Get a random quiz from a specific category (matches keys starting with category)
    pub fn random_quiz_from_category(&self, category: &str) -> Option<Box<dyn Quiz>> {
        let matching: Vec<_> = self
            .entries
            .iter()
            .filter(|e| e.key.starts_with(category))
            .collect();

        if matching.is_empty() {
            return None;
        }
        let idx = rand_index(matching.len());
        Some((matching[idx].generator)())
    }

    /// Get a random quiz from a set of keys
    pub fn random_quiz_from_keys(&self, keys: &[String]) -> Option<Box<dyn Quiz>> {
        let matching: Vec<_> = self
            .entries
            .iter()
            .filter(|e| keys.contains(&e.key))
            .collect();

        if matching.is_empty() {
            return None;
        }
        let idx = rand_index(matching.len());
        Some((matching[idx].generator)())
    }

    /// Get all available categories
    pub fn categories(&self) -> Vec<String> {
        let mut cats: Vec<_> = self.entries.iter().map(|e| e.key.clone()).collect();
        cats.sort();
        cats.dedup();
        cats
    }

    /// Get all registered entries as (key, display_name) pairs
    pub fn generator_entries(&self) -> Vec<(String, String)> {
        self.entries
            .iter()
            .map(|e| (e.key.clone(), e.display_name.clone()))
            .collect()
    }

    /// Create a registry with default quiz generators
    pub fn with_defaults() -> Self {
        let mut registry = Self::new();

        // Math quiz types
        registry.register("math_simple", "Simple +/-", math::generate_simple_add_sub_quiz);
        registry.register("math_advanced", "Advanced +/-", math::generate_advanced_add_sub_quiz);
        registry.register("math_multiply", "+/- and *", math::generate_add_sub_multiply_quiz);
        registry.register("math_division", "Division", math::generate_division_quiz);

        // Geography
        registry.register("geography", "Country ID", geography::generate_geography_quiz);
        registry.register("geography_capital", "Capital Cities", geography::generate_capital_quiz);

        // Spanish vocabulary
        registry.register(
            "spanish_en_to_es",
            "Spanish (EN→ES)",
            vocabulary::spanish::generate_spanish_en_to_es_quiz,
        );
        registry.register(
            "spanish_es_to_en",
            "Spanish (ES→EN)",
            vocabulary::spanish::generate_spanish_es_to_en_quiz,
        );

        registry
    }
}

impl Default for QuizRegistry {
    fn default() -> Self {
        Self::with_defaults()
    }
}

/// Simple random index generator using system time
fn rand_index(max: usize) -> usize {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .subsec_nanos() as usize;
    nanos % max
}
