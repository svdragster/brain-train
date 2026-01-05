use super::Quiz;

/// A placeholder quiz for testing the UI
pub struct PlaceholderQuiz {
    id: String,
    question: String,
    options: Vec<String>,
    correct_index: usize,
}

impl PlaceholderQuiz {
    pub fn new() -> Self {
        Self {
            id: "placeholder_math_2plus2".to_string(),
            question: "What is 2 + 2?".to_string(),
            options: vec![
                "3".to_string(),
                "4".to_string(),
                "5".to_string(),
                "22".to_string(),
            ],
            correct_index: 1,
        }
    }
}

impl Quiz for PlaceholderQuiz {
    fn id(&self) -> &str {
        &self.id
    }

    fn question(&self) -> &str {
        &self.question
    }

    fn options(&self) -> Vec<String> {
        self.options.clone()
    }

    fn check_answer(&self, answer: &str) -> bool {
        answer == self.options[self.correct_index]
    }

    fn category(&self) -> &str {
        "placeholder"
    }

    fn correct_answer(&self) -> &str {
        &self.options[self.correct_index]
    }
}

/// Generator function for the quiz registry
pub fn generate_placeholder_quiz() -> Box<dyn Quiz> {
    Box::new(PlaceholderQuiz::new())
}
