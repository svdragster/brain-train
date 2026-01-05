# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Build Commands

```bash
cargo build              # Build the project
cargo run                # Run with default settings (5 random quizzes)
cargo run -- --random 3  # Run with 3 random quizzes
cargo run -- --category math  # Filter by category
cargo run -- --stats     # Print statistics and exit (no GUI)
```

## Architecture

Brain Train is a quiz application built with GPUI (Zed's GPU-accelerated UI framework). Linux and macOS only.

### Core Flow

`BrainTrainApp` (`src/app.rs`) is the root view managing three screens: Main → Quiz → Results. Shared state (`AppState`) holds stats, persistence store, and quiz registry in `Arc<Mutex<>>`.

### Quiz System

- `Quiz` trait (`src/quiz/mod.rs`) - Interface with `id()`, `question()`, `options()`, `check_answer()`, `correct_answer()`, `category()`
- `QuizRegistry` - Maps keys to generator functions, provides random selection by category/keys
- Quiz types: `math.rs` (arithmetic), `geography/` (country identification with map rendering)

**Adding new quiz types:**
1. Implement `Quiz` trait in `src/quiz/`
2. Add generator: `pub fn generate_X_quiz() -> Box<dyn Quiz>`
3. Register in `QuizRegistry::with_defaults()`

### Persistence

SQLite at `~/.local/share/brain-train/brain-train.db`. Tables: `user_stats`, `category_stats`, `question_history`. Uses SM-2 inspired spaced repetition via `QuestionHistory` (ease_factor, interval_days, next_review_due).

### GPUI Patterns

```rust
fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement
cx.listener(|this, _, _, cx| { ... })  // Event handlers
cx.notify()                             // Trigger re-render after state change
```
