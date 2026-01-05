use super::{QuestionHistory, StoreError, UserStats};
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection};
use std::collections::HashMap;
use std::path::PathBuf;

/// SQLite-based storage for user stats and question history
pub struct SqliteStore {
    conn: Connection,
}

impl SqliteStore {
    /// Create a new SqliteStore with the default path
    pub fn new() -> Result<Self, StoreError> {
        let path = Self::default_path();
        Self::with_path(&path)
    }

    /// Create a SqliteStore with a custom path
    pub fn with_path(path: &PathBuf) -> Result<Self, StoreError> {
        // Ensure parent directory exists
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let conn = Connection::open(path)?;
        let store = Self { conn };
        store.init_schema()?;
        Ok(store)
    }

    /// Get the default database path
    fn default_path() -> PathBuf {
        dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("brain-train")
            .join("brain-train.db")
    }

    /// Initialize the database schema
    fn init_schema(&self) -> Result<(), StoreError> {
        self.conn.execute_batch(
            "
            -- Aggregate user statistics
            CREATE TABLE IF NOT EXISTS user_stats (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                total_answered INTEGER NOT NULL DEFAULT 0,
                correct_answers INTEGER NOT NULL DEFAULT 0,
                current_streak INTEGER NOT NULL DEFAULT 0,
                best_streak INTEGER NOT NULL DEFAULT 0,
                last_played TEXT
            );

            -- Insert default row if not exists
            INSERT OR IGNORE INTO user_stats (id) VALUES (1);

            -- Per-category statistics
            CREATE TABLE IF NOT EXISTS category_stats (
                category TEXT PRIMARY KEY,
                total_answered INTEGER NOT NULL DEFAULT 0,
                correct_answers INTEGER NOT NULL DEFAULT 0
            );

            -- Question-level history for spaced repetition
            CREATE TABLE IF NOT EXISTS question_history (
                question_id TEXT PRIMARY KEY,
                category TEXT NOT NULL,
                times_correct INTEGER NOT NULL DEFAULT 0,
                times_wrong INTEGER NOT NULL DEFAULT 0,
                last_answered TEXT NOT NULL,
                next_review_due TEXT NOT NULL,
                ease_factor REAL NOT NULL DEFAULT 2.5,
                interval_days INTEGER NOT NULL DEFAULT 1
            );

            -- Index for efficient due-for-review queries
            CREATE INDEX IF NOT EXISTS idx_next_review
                ON question_history(next_review_due);
            CREATE INDEX IF NOT EXISTS idx_category
                ON question_history(category);
            ",
        )?;
        Ok(())
    }

    /// Load aggregate user statistics
    pub fn load_stats(&self) -> Result<UserStats, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT total_answered, correct_answers, current_streak, best_streak, last_played
             FROM user_stats WHERE id = 1",
        )?;

        let stats = stmt.query_row([], |row| {
            let last_played: Option<String> = row.get(4)?;
            Ok(UserStats {
                total_answered: row.get(0)?,
                correct_answers: row.get(1)?,
                current_streak: row.get(2)?,
                best_streak: row.get(3)?,
                last_played: last_played.and_then(|s| DateTime::parse_from_rfc3339(&s).ok())
                    .map(|dt| dt.with_timezone(&Utc)),
                category_stats: HashMap::new(), // Loaded separately
            })
        })?;

        // Load category stats
        let mut stats = stats;
        let mut cat_stmt = self
            .conn
            .prepare("SELECT category, total_answered, correct_answers FROM category_stats")?;
        let cat_iter = cat_stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                super::CategoryStats {
                    total_answered: row.get(1)?,
                    correct_answers: row.get(2)?,
                },
            ))
        })?;

        for cat_result in cat_iter {
            let (category, cat_stats) = cat_result?;
            stats.category_stats.insert(category, cat_stats);
        }

        Ok(stats)
    }

    /// Record an answer and update all relevant statistics
    pub fn record_answer(
        &self,
        question_id: &str,
        category: &str,
        correct: bool,
    ) -> Result<(), StoreError> {
        let now = Utc::now();
        let now_str = now.to_rfc3339();

        // Update aggregate stats
        let streak_update = if correct {
            "current_streak = current_streak + 1,
             best_streak = MAX(best_streak, current_streak + 1)"
        } else {
            "current_streak = 0"
        };

        self.conn.execute(
            &format!(
                "UPDATE user_stats SET
                    total_answered = total_answered + 1,
                    correct_answers = correct_answers + {},
                    {},
                    last_played = ?
                 WHERE id = 1",
                if correct { 1 } else { 0 },
                streak_update
            ),
            params![now_str],
        )?;

        // Update category stats
        self.conn.execute(
            "INSERT INTO category_stats (category, total_answered, correct_answers)
             VALUES (?, 1, ?)
             ON CONFLICT(category) DO UPDATE SET
                total_answered = total_answered + 1,
                correct_answers = correct_answers + ?",
            params![category, if correct { 1 } else { 0 }, if correct { 1 } else { 0 }],
        )?;

        // Update question history with spaced repetition logic
        self.update_question_history(question_id, category, correct, &now)?;

        Ok(())
    }

    /// Update question history using SM-2 inspired algorithm
    fn update_question_history(
        &self,
        question_id: &str,
        category: &str,
        correct: bool,
        now: &DateTime<Utc>,
    ) -> Result<(), StoreError> {
        let now_str = now.to_rfc3339();

        // Get existing history or create new
        let existing: Option<(i32, i32, f64, i32)> = self
            .conn
            .query_row(
                "SELECT times_correct, times_wrong, ease_factor, interval_days
                 FROM question_history WHERE question_id = ?",
                params![question_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .ok();

        let (times_correct, times_wrong, ease_factor, interval_days) = existing
            .map(|(tc, tw, ef, id)| {
                if correct {
                    (tc + 1, tw, ef, id)
                } else {
                    (tc, tw + 1, ef, id)
                }
            })
            .unwrap_or_else(|| {
                if correct {
                    (1, 0, 2.5, 1)
                } else {
                    (0, 1, 2.5, 1)
                }
            });

        // SM-2 inspired ease factor adjustment
        let new_ease = if correct {
            (ease_factor + 0.1).min(3.0)
        } else {
            (ease_factor - 0.3).max(1.3)
        };

        // Calculate next interval
        let new_interval = if correct {
            if interval_days == 1 {
                3 // First correct: review in 3 days
            } else {
                ((interval_days as f64) * new_ease).round() as i32
            }
        } else {
            1 // Wrong answer: review tomorrow
        };

        let next_review = *now + chrono::Duration::days(new_interval as i64);
        let next_review_str = next_review.to_rfc3339();

        self.conn.execute(
            "INSERT INTO question_history
                (question_id, category, times_correct, times_wrong, last_answered,
                 next_review_due, ease_factor, interval_days)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT(question_id) DO UPDATE SET
                times_correct = ?,
                times_wrong = ?,
                last_answered = ?,
                next_review_due = ?,
                ease_factor = ?,
                interval_days = ?",
            params![
                question_id,
                category,
                times_correct,
                times_wrong,
                now_str,
                next_review_str,
                new_ease,
                new_interval,
                // For the UPDATE part:
                times_correct,
                times_wrong,
                now_str,
                next_review_str,
                new_ease,
                new_interval,
            ],
        )?;

        Ok(())
    }

    /// Get questions due for review
    pub fn get_due_questions(
        &self,
        limit: usize,
        category: Option<&str>,
    ) -> Result<Vec<QuestionHistory>, StoreError> {
        let now_str = Utc::now().to_rfc3339();

        let query = match category {
            Some(_) => {
                "SELECT question_id, category, times_correct, times_wrong,
                        last_answered, next_review_due, ease_factor, interval_days
                 FROM question_history
                 WHERE next_review_due <= ? AND category = ?
                 ORDER BY next_review_due ASC, times_wrong DESC
                 LIMIT ?"
            }
            None => {
                "SELECT question_id, category, times_correct, times_wrong,
                        last_answered, next_review_due, ease_factor, interval_days
                 FROM question_history
                 WHERE next_review_due <= ?
                 ORDER BY next_review_due ASC, times_wrong DESC
                 LIMIT ?"
            }
        };

        let mut stmt = self.conn.prepare(query)?;

        let rows = match category {
            Some(cat) => stmt.query_map(params![now_str, cat, limit], Self::row_to_history)?,
            None => stmt.query_map(params![now_str, limit], Self::row_to_history)?,
        };

        let mut results = Vec::new();
        for row in rows {
            results.push(row?);
        }
        Ok(results)
    }

    /// Get question history by ID
    pub fn get_question_history(&self, question_id: &str) -> Result<Option<QuestionHistory>, StoreError> {
        let result = self.conn.query_row(
            "SELECT question_id, category, times_correct, times_wrong,
                    last_answered, next_review_due, ease_factor, interval_days
             FROM question_history WHERE question_id = ?",
            params![question_id],
            Self::row_to_history,
        );

        match result {
            Ok(history) => Ok(Some(history)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// Get worst performing questions
    pub fn get_worst_questions(
        &self,
        limit: usize,
        category: Option<&str>,
    ) -> Result<Vec<QuestionHistory>, StoreError> {
        let query = match category {
            Some(_) => {
                "SELECT question_id, category, times_correct, times_wrong,
                        last_answered, next_review_due, ease_factor, interval_days
                 FROM question_history
                 WHERE category = ? AND times_wrong > 0
                 ORDER BY (times_wrong * 1.0 / (times_correct + times_wrong + 1)) DESC
                 LIMIT ?"
            }
            None => {
                "SELECT question_id, category, times_correct, times_wrong,
                        last_answered, next_review_due, ease_factor, interval_days
                 FROM question_history
                 WHERE times_wrong > 0
                 ORDER BY (times_wrong * 1.0 / (times_correct + times_wrong + 1)) DESC
                 LIMIT ?"
            }
        };

        let mut stmt = self.conn.prepare(query)?;

        let rows = match category {
            Some(cat) => stmt.query_map(params![cat, limit], Self::row_to_history)?,
            None => stmt.query_map(params![limit], Self::row_to_history)?,
        };

        let mut results = Vec::new();
        for row in rows {
            results.push(row?);
        }
        Ok(results)
    }

    fn row_to_history(row: &rusqlite::Row) -> rusqlite::Result<QuestionHistory> {
        let last_answered: String = row.get(4)?;
        let next_review_due: String = row.get(5)?;

        Ok(QuestionHistory {
            question_id: row.get(0)?,
            category: row.get(1)?,
            times_correct: row.get(2)?,
            times_wrong: row.get(3)?,
            last_answered: DateTime::parse_from_rfc3339(&last_answered)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
            next_review_due: DateTime::parse_from_rfc3339(&next_review_due)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
            ease_factor: row.get(6)?,
            interval_days: row.get(7)?,
        })
    }
}

impl Default for SqliteStore {
    fn default() -> Self {
        Self::new().expect("Failed to create default SqliteStore")
    }
}
