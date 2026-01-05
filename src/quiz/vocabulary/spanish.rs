use super::words::{PartOfSpeech, WordPair};
use super::{TranslationDirection, VocabularyQuiz};
use crate::quiz::Quiz;
use std::sync::LazyLock;

/// High-frequency Spanish vocabulary words for English speakers
pub static SPANISH_WORDS: LazyLock<Vec<WordPair>> = LazyLock::new(|| {
    use PartOfSpeech::*;
    vec![
        // === ARTICLES (4) ===
        WordPair { id: "the_m", english: "the (masculine)", target: "el", part_of_speech: Article },
        WordPair { id: "the_f", english: "the (feminine)", target: "la", part_of_speech: Article },
        WordPair { id: "a_m", english: "a/an (masculine)", target: "un", part_of_speech: Article },
        WordPair { id: "a_f", english: "a/an (feminine)", target: "una", part_of_speech: Article },

        // === PRONOUNS (15) ===
        WordPair { id: "i", english: "I", target: "yo", part_of_speech: Pronoun },
        WordPair { id: "you_informal", english: "you (informal)", target: "tú", part_of_speech: Pronoun },
        WordPair { id: "he", english: "he", target: "él", part_of_speech: Pronoun },
        WordPair { id: "she", english: "she", target: "ella", part_of_speech: Pronoun },
        WordPair { id: "we", english: "we", target: "nosotros", part_of_speech: Pronoun },
        WordPair { id: "they_m", english: "they (masculine)", target: "ellos", part_of_speech: Pronoun },
        WordPair { id: "they_f", english: "they (feminine)", target: "ellas", part_of_speech: Pronoun },
        WordPair { id: "you_formal", english: "you (formal)", target: "usted", part_of_speech: Pronoun },
        WordPair { id: "this_m", english: "this (masculine)", target: "este", part_of_speech: Pronoun },
        WordPair { id: "this_f", english: "this (feminine)", target: "esta", part_of_speech: Pronoun },
        WordPair { id: "that_m", english: "that (masculine)", target: "ese", part_of_speech: Pronoun },
        WordPair { id: "that_f", english: "that (feminine)", target: "esa", part_of_speech: Pronoun },
        WordPair { id: "what", english: "what", target: "qué", part_of_speech: Pronoun },
        WordPair { id: "who", english: "who", target: "quién", part_of_speech: Pronoun },
        WordPair { id: "nothing", english: "nothing", target: "nada", part_of_speech: Pronoun },

        // === COMMON VERBS (40) ===
        WordPair { id: "to_be_ser", english: "to be (permanent)", target: "ser", part_of_speech: Verb },
        WordPair { id: "to_be_estar", english: "to be (temporary)", target: "estar", part_of_speech: Verb },
        WordPair { id: "to_have", english: "to have", target: "tener", part_of_speech: Verb },
        WordPair { id: "to_do", english: "to do/make", target: "hacer", part_of_speech: Verb },
        WordPair { id: "to_go", english: "to go", target: "ir", part_of_speech: Verb },
        WordPair { id: "to_say", english: "to say/tell", target: "decir", part_of_speech: Verb },
        WordPair { id: "to_know_saber", english: "to know (facts)", target: "saber", part_of_speech: Verb },
        WordPair { id: "to_know_conocer", english: "to know (people)", target: "conocer", part_of_speech: Verb },
        WordPair { id: "to_want", english: "to want", target: "querer", part_of_speech: Verb },
        WordPair { id: "to_can", english: "to be able to/can", target: "poder", part_of_speech: Verb },
        WordPair { id: "to_come", english: "to come", target: "venir", part_of_speech: Verb },
        WordPair { id: "to_see", english: "to see", target: "ver", part_of_speech: Verb },
        WordPair { id: "to_give", english: "to give", target: "dar", part_of_speech: Verb },
        WordPair { id: "to_take", english: "to take", target: "tomar", part_of_speech: Verb },
        WordPair { id: "to_find", english: "to find", target: "encontrar", part_of_speech: Verb },
        WordPair { id: "to_think", english: "to think", target: "pensar", part_of_speech: Verb },
        WordPair { id: "to_leave", english: "to leave", target: "salir", part_of_speech: Verb },
        WordPair { id: "to_arrive", english: "to arrive", target: "llegar", part_of_speech: Verb },
        WordPair { id: "to_pass", english: "to pass/happen", target: "pasar", part_of_speech: Verb },
        WordPair { id: "to_stay", english: "to stay/remain", target: "quedar", part_of_speech: Verb },
        WordPair { id: "to_believe", english: "to believe", target: "creer", part_of_speech: Verb },
        WordPair { id: "to_speak", english: "to speak", target: "hablar", part_of_speech: Verb },
        WordPair { id: "to_carry", english: "to carry/wear", target: "llevar", part_of_speech: Verb },
        WordPair { id: "to_follow", english: "to follow", target: "seguir", part_of_speech: Verb },
        WordPair { id: "to_put", english: "to put", target: "poner", part_of_speech: Verb },
        WordPair { id: "to_seem", english: "to seem", target: "parecer", part_of_speech: Verb },
        WordPair { id: "to_eat", english: "to eat", target: "comer", part_of_speech: Verb },
        WordPair { id: "to_drink", english: "to drink", target: "beber", part_of_speech: Verb },
        WordPair { id: "to_live", english: "to live", target: "vivir", part_of_speech: Verb },
        WordPair { id: "to_work", english: "to work", target: "trabajar", part_of_speech: Verb },
        WordPair { id: "to_call", english: "to call", target: "llamar", part_of_speech: Verb },
        WordPair { id: "to_need", english: "to need", target: "necesitar", part_of_speech: Verb },
        WordPair { id: "to_read", english: "to read", target: "leer", part_of_speech: Verb },
        WordPair { id: "to_write", english: "to write", target: "escribir", part_of_speech: Verb },
        WordPair { id: "to_sleep", english: "to sleep", target: "dormir", part_of_speech: Verb },
        WordPair { id: "to_buy", english: "to buy", target: "comprar", part_of_speech: Verb },
        WordPair { id: "to_open", english: "to open", target: "abrir", part_of_speech: Verb },
        WordPair { id: "to_close", english: "to close", target: "cerrar", part_of_speech: Verb },
        WordPair { id: "to_begin", english: "to begin", target: "empezar", part_of_speech: Verb },
        WordPair { id: "to_end", english: "to end/finish", target: "terminar", part_of_speech: Verb },

        // === COMMON NOUNS (50) ===
        WordPair { id: "time", english: "time", target: "tiempo", part_of_speech: Noun },
        WordPair { id: "year", english: "year", target: "año", part_of_speech: Noun },
        WordPair { id: "day", english: "day", target: "día", part_of_speech: Noun },
        WordPair { id: "man", english: "man", target: "hombre", part_of_speech: Noun },
        WordPair { id: "woman", english: "woman", target: "mujer", part_of_speech: Noun },
        WordPair { id: "child", english: "child", target: "niño", part_of_speech: Noun },
        WordPair { id: "life", english: "life", target: "vida", part_of_speech: Noun },
        WordPair { id: "world", english: "world", target: "mundo", part_of_speech: Noun },
        WordPair { id: "house", english: "house", target: "casa", part_of_speech: Noun },
        WordPair { id: "country", english: "country", target: "país", part_of_speech: Noun },
        WordPair { id: "hand", english: "hand", target: "mano", part_of_speech: Noun },
        WordPair { id: "part", english: "part", target: "parte", part_of_speech: Noun },
        WordPair { id: "place", english: "place", target: "lugar", part_of_speech: Noun },
        WordPair { id: "case", english: "case", target: "caso", part_of_speech: Noun },
        WordPair { id: "week", english: "week", target: "semana", part_of_speech: Noun },
        WordPair { id: "work_noun", english: "work (noun)", target: "trabajo", part_of_speech: Noun },
        WordPair { id: "thing", english: "thing", target: "cosa", part_of_speech: Noun },
        WordPair { id: "moment", english: "moment", target: "momento", part_of_speech: Noun },
        WordPair { id: "form", english: "form/way", target: "forma", part_of_speech: Noun },
        WordPair { id: "government", english: "government", target: "gobierno", part_of_speech: Noun },
        WordPair { id: "water", english: "water", target: "agua", part_of_speech: Noun },
        WordPair { id: "word", english: "word", target: "palabra", part_of_speech: Noun },
        WordPair { id: "family", english: "family", target: "familia", part_of_speech: Noun },
        WordPair { id: "fact", english: "fact", target: "hecho", part_of_speech: Noun },
        WordPair { id: "month", english: "month", target: "mes", part_of_speech: Noun },
        WordPair { id: "night", english: "night", target: "noche", part_of_speech: Noun },
        WordPair { id: "point", english: "point", target: "punto", part_of_speech: Noun },
        WordPair { id: "head", english: "head", target: "cabeza", part_of_speech: Noun },
        WordPair { id: "end_noun", english: "end (noun)", target: "fin", part_of_speech: Noun },
        WordPair { id: "way", english: "way/road", target: "camino", part_of_speech: Noun },
        WordPair { id: "number", english: "number", target: "número", part_of_speech: Noun },
        WordPair { id: "book", english: "book", target: "libro", part_of_speech: Noun },
        WordPair { id: "city", english: "city", target: "ciudad", part_of_speech: Noun },
        WordPair { id: "problem", english: "problem", target: "problema", part_of_speech: Noun },
        WordPair { id: "money", english: "money", target: "dinero", part_of_speech: Noun },
        WordPair { id: "mother", english: "mother", target: "madre", part_of_speech: Noun },
        WordPair { id: "father", english: "father", target: "padre", part_of_speech: Noun },
        WordPair { id: "friend", english: "friend", target: "amigo", part_of_speech: Noun },
        WordPair { id: "door", english: "door", target: "puerta", part_of_speech: Noun },
        WordPair { id: "eye", english: "eye", target: "ojo", part_of_speech: Noun },
        WordPair { id: "question", english: "question", target: "pregunta", part_of_speech: Noun },
        WordPair { id: "name", english: "name", target: "nombre", part_of_speech: Noun },
        WordPair { id: "hour", english: "hour", target: "hora", part_of_speech: Noun },
        WordPair { id: "car", english: "car", target: "coche", part_of_speech: Noun },
        WordPair { id: "food", english: "food", target: "comida", part_of_speech: Noun },
        WordPair { id: "street", english: "street", target: "calle", part_of_speech: Noun },
        WordPair { id: "school", english: "school", target: "escuela", part_of_speech: Noun },
        WordPair { id: "dog", english: "dog", target: "perro", part_of_speech: Noun },
        WordPair { id: "cat", english: "cat", target: "gato", part_of_speech: Noun },
        WordPair { id: "love", english: "love", target: "amor", part_of_speech: Noun },

        // === ADJECTIVES (25) ===
        WordPair { id: "good", english: "good", target: "bueno", part_of_speech: Adjective },
        WordPair { id: "bad", english: "bad", target: "malo", part_of_speech: Adjective },
        WordPair { id: "new", english: "new", target: "nuevo", part_of_speech: Adjective },
        WordPair { id: "old", english: "old", target: "viejo", part_of_speech: Adjective },
        WordPair { id: "big", english: "big", target: "grande", part_of_speech: Adjective },
        WordPair { id: "small", english: "small", target: "pequeño", part_of_speech: Adjective },
        WordPair { id: "first", english: "first", target: "primero", part_of_speech: Adjective },
        WordPair { id: "last", english: "last", target: "último", part_of_speech: Adjective },
        WordPair { id: "long", english: "long", target: "largo", part_of_speech: Adjective },
        WordPair { id: "short", english: "short", target: "corto", part_of_speech: Adjective },
        WordPair { id: "same", english: "same", target: "mismo", part_of_speech: Adjective },
        WordPair { id: "other", english: "other", target: "otro", part_of_speech: Adjective },
        WordPair { id: "important", english: "important", target: "importante", part_of_speech: Adjective },
        WordPair { id: "possible", english: "possible", target: "posible", part_of_speech: Adjective },
        WordPair { id: "young", english: "young", target: "joven", part_of_speech: Adjective },
        WordPair { id: "true", english: "true", target: "verdadero", part_of_speech: Adjective },
        WordPair { id: "beautiful", english: "beautiful", target: "hermoso", part_of_speech: Adjective },
        WordPair { id: "happy", english: "happy", target: "feliz", part_of_speech: Adjective },
        WordPair { id: "sad", english: "sad", target: "triste", part_of_speech: Adjective },
        WordPair { id: "easy", english: "easy", target: "fácil", part_of_speech: Adjective },
        WordPair { id: "difficult", english: "difficult", target: "difícil", part_of_speech: Adjective },
        WordPair { id: "hot", english: "hot", target: "caliente", part_of_speech: Adjective },
        WordPair { id: "cold", english: "cold", target: "frío", part_of_speech: Adjective },
        WordPair { id: "full", english: "full", target: "lleno", part_of_speech: Adjective },
        WordPair { id: "empty", english: "empty", target: "vacío", part_of_speech: Adjective },

        // === PREPOSITIONS (10) ===
        WordPair { id: "of", english: "of", target: "de", part_of_speech: Preposition },
        WordPair { id: "in", english: "in", target: "en", part_of_speech: Preposition },
        WordPair { id: "to", english: "to", target: "a", part_of_speech: Preposition },
        WordPair { id: "with", english: "with", target: "con", part_of_speech: Preposition },
        WordPair { id: "for", english: "for", target: "para", part_of_speech: Preposition },
        WordPair { id: "by", english: "by", target: "por", part_of_speech: Preposition },
        WordPair { id: "from", english: "from", target: "desde", part_of_speech: Preposition },
        WordPair { id: "without", english: "without", target: "sin", part_of_speech: Preposition },
        WordPair { id: "between", english: "between", target: "entre", part_of_speech: Preposition },
        WordPair { id: "after", english: "after", target: "después", part_of_speech: Preposition },

        // === ADVERBS (10) ===
        WordPair { id: "not", english: "not", target: "no", part_of_speech: Adverb },
        WordPair { id: "more", english: "more", target: "más", part_of_speech: Adverb },
        WordPair { id: "very", english: "very", target: "muy", part_of_speech: Adverb },
        WordPair { id: "well", english: "well", target: "bien", part_of_speech: Adverb },
        WordPair { id: "also", english: "also", target: "también", part_of_speech: Adverb },
        WordPair { id: "now", english: "now", target: "ahora", part_of_speech: Adverb },
        WordPair { id: "always", english: "always", target: "siempre", part_of_speech: Adverb },
        WordPair { id: "never", english: "never", target: "nunca", part_of_speech: Adverb },
        WordPair { id: "here", english: "here", target: "aquí", part_of_speech: Adverb },
        WordPair { id: "there", english: "there", target: "allí", part_of_speech: Adverb },

        // === CONJUNCTIONS (5) ===
        WordPair { id: "and", english: "and", target: "y", part_of_speech: Conjunction },
        WordPair { id: "but", english: "but", target: "pero", part_of_speech: Conjunction },
        WordPair { id: "or", english: "or", target: "o", part_of_speech: Conjunction },
        WordPair { id: "because", english: "because", target: "porque", part_of_speech: Conjunction },
        WordPair { id: "if", english: "if", target: "si", part_of_speech: Conjunction },

        // === NUMBERS (6) ===
        WordPair { id: "one", english: "one", target: "uno", part_of_speech: Number },
        WordPair { id: "two", english: "two", target: "dos", part_of_speech: Number },
        WordPair { id: "three", english: "three", target: "tres", part_of_speech: Number },
        WordPair { id: "four", english: "four", target: "cuatro", part_of_speech: Number },
        WordPair { id: "five", english: "five", target: "cinco", part_of_speech: Number },
        WordPair { id: "ten", english: "ten", target: "diez", part_of_speech: Number },
    ]
});

/// Get all Spanish words
pub fn all_words() -> &'static [WordPair] {
    &SPANISH_WORDS
}

/// Generator: English to Spanish
pub fn generate_spanish_en_to_es_quiz() -> Box<dyn Quiz> {
    Box::new(VocabularyQuiz::new(
        all_words(),
        "es",
        "Spanish",
        TranslationDirection::EnglishToTarget,
    ))
}

/// Generator: Spanish to English
pub fn generate_spanish_es_to_en_quiz() -> Box<dyn Quiz> {
    Box::new(VocabularyQuiz::new(
        all_words(),
        "es",
        "Spanish",
        TranslationDirection::TargetToEnglish,
    ))
}
