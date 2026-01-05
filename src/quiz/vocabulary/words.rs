/// Part of speech categorization for vocabulary words
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartOfSpeech {
    Noun,
    Verb,
    Adjective,
    Adverb,
    Pronoun,
    Preposition,
    Conjunction,
    Article,
    Number,
    Other,
}

/// A vocabulary word pair for language learning
#[derive(Clone, Debug)]
pub struct WordPair {
    /// Unique identifier (e.g., "house", "to_go")
    pub id: &'static str,
    /// English word/phrase
    pub english: &'static str,
    /// Target language word/phrase
    pub target: &'static str,
    /// Part of speech
    pub part_of_speech: PartOfSpeech,
}
