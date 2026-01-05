pub mod sqlite_store;

pub use sqlite_store::SqliteStore;

use chrono::{DateTime, Utc};
use std::collections::HashMap;

/// Statistics for a specific category
#[derive(Debug, Clone, Default)]
pub struct CategoryStats {
    pub total_answered: u32,
    pub correct_answers: u32,
}

impl CategoryStats {
    pub fn accuracy(&self) -> f64 {
        if self.total_answered == 0 {
            0.0
        } else {
            (self.correct_answers as f64 / self.total_answered as f64) * 100.0
        }
    }
}

/// Aggregate user statistics
#[derive(Debug, Clone, Default)]
pub struct UserStats {
    pub total_answered: u32,
    pub correct_answers: u32,
    pub current_streak: u32,
    pub best_streak: u32,
    pub last_played: Option<DateTime<Utc>>,
    pub category_stats: HashMap<String, CategoryStats>,
}

impl UserStats {
    pub fn accuracy(&self) -> f64 {
        if self.total_answered == 0 {
            0.0
        } else {
            (self.correct_answers as f64 / self.total_answered as f64) * 100.0
        }
    }
}

/// Question-level history for spaced repetition
#[derive(Debug, Clone)]
pub struct QuestionHistory {
    pub question_id: String,
    pub category: String,
    pub times_correct: u32,
    pub times_wrong: u32,
    pub last_answered: DateTime<Utc>,
    pub next_review_due: DateTime<Utc>,
    pub ease_factor: f64,
    pub interval_days: i32,
}

impl QuestionHistory {
    pub fn accuracy(&self) -> f64 {
        let total = self.times_correct + self.times_wrong;
        if total == 0 {
            0.0
        } else {
            (self.times_correct as f64 / total as f64) * 100.0
        }
    }

    pub fn is_due(&self) -> bool {
        self.next_review_due <= Utc::now()
    }
}

/// Error type for store operations
#[derive(Debug)]
pub enum StoreError {
    Io(std::io::Error),
    Database(rusqlite::Error),
}

impl From<std::io::Error> for StoreError {
    fn from(err: std::io::Error) -> Self {
        StoreError::Io(err)
    }
}

impl From<rusqlite::Error> for StoreError {
    fn from(err: rusqlite::Error) -> Self {
        StoreError::Database(err)
    }
}

impl std::fmt::Display for StoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StoreError::Io(e) => write!(f, "IO error: {}", e),
            StoreError::Database(e) => write!(f, "Database error: {}", e),
        }
    }
}

impl std::error::Error for StoreError {}
