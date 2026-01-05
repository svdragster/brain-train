//! Capital city quiz - identify the capital of a highlighted country

use super::capitals::get_capital;
use super::world_data::WORLD_DATA;
use crate::quiz::Quiz;
use std::time::{SystemTime, UNIX_EPOCH};

/// A geography quiz question - identify the capital of a highlighted country
pub struct CapitalQuiz {
    id: String,
    target_country_code: String,
    target_country_name: String,
    correct_capital: String,
    options: Vec<String>,
}

impl CapitalQuiz {
    pub fn new() -> Self {
        let world = &*WORLD_DATA;

        // Keep trying until we find a country with a known capital
        let (target, capital) = loop {
            let country = world
                .random_country()
                .expect("No countries loaded in world data");

            if let Some(cap) = get_capital(&country.iso_a3) {
                break (country, cap.to_string());
            }
        };

        // Generate 5 wrong capital answers from same/nearby continents
        let wrong_capitals = world.get_wrong_capitals(target, 5);

        // Build options list
        let mut options: Vec<String> = wrong_capitals;
        options.push(capital.clone());

        // Shuffle options
        shuffle(&mut options);

        Self {
            id: format!("geography_capital_{}", target.iso_a3.to_lowercase()),
            target_country_code: target.iso_a3.clone(),
            target_country_name: target.name.clone(),
            correct_capital: capital,
            options,
        }
    }

    /// Get the ISO code of the target country (for map rendering)
    pub fn target_country_code(&self) -> &str {
        &self.target_country_code
    }

    /// Get the name of the target country (for the question)
    pub fn target_country_name(&self) -> &str {
        &self.target_country_name
    }
}

impl Quiz for CapitalQuiz {
    fn id(&self) -> &str {
        &self.id
    }

    fn question(&self) -> &str {
        // Note: The actual question with the country name is constructed in app.rs
        // This returns a template that app.rs will use
        "What is the capital of this country?"
    }

    fn options(&self) -> Vec<String> {
        self.options.clone()
    }

    fn check_answer(&self, answer: &str) -> bool {
        answer == self.correct_capital
    }

    fn category(&self) -> &str {
        "geography"
    }

    fn correct_answer(&self) -> &str {
        &self.correct_capital
    }
}

/// Generator function for the quiz registry
pub fn generate_capital_quiz() -> Box<dyn Quiz> {
    Box::new(CapitalQuiz::new())
}

/// Shuffle a vector in place using Fisher-Yates
fn shuffle<T>(vec: &mut Vec<T>) {
    let len = vec.len();
    for i in (1..len).rev() {
        let j = (SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos() as usize)
            % (i + 1);
        vec.swap(i, j);
    }
}
