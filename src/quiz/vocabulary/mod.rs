pub mod spanish;
pub mod words;

use crate::quiz::Quiz;
use std::time::{SystemTime, UNIX_EPOCH};
use words::WordPair;

/// Direction of translation for vocabulary quizzes
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TranslationDirection {
    /// Show English word, answer in target language
    EnglishToTarget,
    /// Show target language word, answer in English
    TargetToEnglish,
}

/// A vocabulary quiz question
pub struct VocabularyQuiz {
    id: String,
    question: String,
    correct_answer: String,
    options: Vec<String>,
    category: String,
}

impl VocabularyQuiz {
    /// Create a new vocabulary quiz from word data
    pub fn new(
        words: &[WordPair],
        language_code: &str,
        language_name: &str,
        direction: TranslationDirection,
    ) -> Self {
        // Select random word
        let idx = rand_index(words.len());
        let word = &words[idx];

        // Build question and answer based on direction
        let (question, correct_answer) = match direction {
            TranslationDirection::EnglishToTarget => (
                format!("What is \"{}\" in {}?", word.english, language_name),
                word.target.to_string(),
            ),
            TranslationDirection::TargetToEnglish => (
                format!("What does \"{}\" mean in English?", word.target),
                word.english.to_string(),
            ),
        };

        // Generate distractors (wrong answers)
        let distractors = get_distractors(word, words, direction);

        // Build options and shuffle
        let mut options = distractors;
        options.push(correct_answer.clone());
        shuffle(&mut options);

        // Build unique ID for spaced repetition tracking
        let direction_str = match direction {
            TranslationDirection::EnglishToTarget => "en_to",
            TranslationDirection::TargetToEnglish => "to_en",
        };
        let id = format!("vocab_{}_{}_{}", language_code, direction_str, word.id);

        // Category matches registry key
        let category = match direction {
            TranslationDirection::EnglishToTarget => format!("{}_en_to_{}", language_code, language_code),
            TranslationDirection::TargetToEnglish => format!("{}_{}_to_en", language_code, language_code),
        };

        Self {
            id,
            question,
            correct_answer,
            options,
            category,
        }
    }
}

impl Quiz for VocabularyQuiz {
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
        answer == self.correct_answer
    }

    fn category(&self) -> &str {
        &self.category
    }

    fn correct_answer(&self) -> &str {
        &self.correct_answer
    }
}

/// Get 3 plausible wrong answers, preferring same part of speech
fn get_distractors(word: &WordPair, all_words: &[WordPair], direction: TranslationDirection) -> Vec<String> {
    // First try: same part of speech
    let mut candidates: Vec<&WordPair> = all_words
        .iter()
        .filter(|w| w.id != word.id && w.part_of_speech == word.part_of_speech)
        .collect();

    // Fallback: any other word if not enough same-POS words
    if candidates.len() < 3 {
        candidates = all_words.iter().filter(|w| w.id != word.id).collect();
    }

    shuffle_slice(&mut candidates);

    candidates
        .into_iter()
        .take(3)
        .map(|w| match direction {
            TranslationDirection::EnglishToTarget => w.target.to_string(),
            TranslationDirection::TargetToEnglish => w.english.to_string(),
        })
        .collect()
}

/// Random index using system time (matches existing codebase pattern)
fn rand_index(max: usize) -> usize {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .subsec_nanos() as usize;
    nanos % max
}

/// Shuffle a Vec in place (Fisher-Yates)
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

/// Shuffle a slice in place
fn shuffle_slice<T>(slice: &mut [T]) {
    let len = slice.len();
    for i in (1..len).rev() {
        let j = (SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos() as usize)
            % (i + 1);
        slice.swap(i, j);
    }
}
