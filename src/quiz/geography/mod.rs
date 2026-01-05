pub mod capital_quiz;
pub mod capitals;
pub mod country;
pub mod map_view;
pub mod world_data;

use crate::quiz::Quiz;
use std::time::{SystemTime, UNIX_EPOCH};
use world_data::WORLD_DATA;

pub use capital_quiz::generate_capital_quiz;

/// A geography quiz question - identify the highlighted country
pub struct GeographyQuiz {
    id: String,
    target_country_code: String,
    target_name: String,
    options: Vec<String>,
}

impl GeographyQuiz {
    pub fn new() -> Self {
        let world = &*WORLD_DATA;

        // Select random country
        let target = world
            .random_country()
            .expect("No countries loaded in world data");

        // Generate 5 wrong answers from same/nearby continents
        let wrong_answers = world.get_wrong_answers(target, 5);

        // Build options list
        let mut options: Vec<String> = wrong_answers.iter().map(|c| c.name.clone()).collect();
        options.push(target.name.clone());

        // Shuffle options
        shuffle(&mut options);

        Self {
            id: format!("geography_identify_{}", target.iso_a3.to_lowercase()),
            target_country_code: target.iso_a3.clone(),
            target_name: target.name.clone(),
            options,
        }
    }

    /// Get the ISO code of the target country (for map rendering)
    pub fn target_country_code(&self) -> &str {
        &self.target_country_code
    }
}

impl Quiz for GeographyQuiz {
    fn id(&self) -> &str {
        &self.id
    }

    fn question(&self) -> &str {
        "Which country is highlighted on the map?"
    }

    fn options(&self) -> Vec<String> {
        self.options.clone()
    }

    fn check_answer(&self, answer: &str) -> bool {
        answer == self.target_name
    }

    fn category(&self) -> &str {
        "geography"
    }

    fn correct_answer(&self) -> &str {
        &self.target_name
    }
}

/// Generator function for the quiz registry
pub fn generate_geography_quiz() -> Box<dyn Quiz> {
    Box::new(GeographyQuiz::new())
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
