# Brain Train

A quiz application built with [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui) (Zed's GPU-accelerated UI framework).

## Features

- Multiple choice quizzes (currently math: addition/subtraction)
- Spaced repetition scheduling (SM-2 inspired)
- Progress tracking with SQLite persistence

## Requirements

- Linux or macOS (GPUI limitation)
- Rust toolchain

## Usage

```bash
cargo run                     # 5 random quizzes
cargo run -- --random 3       # 3 random quizzes
cargo run -- --category math  # Filter by category
cargo run -- --stats          # Print statistics
```

## Adding Quiz Types

1. Create module in `src/quiz/` implementing `Quiz` trait
2. Add generator function returning `Box<dyn Quiz>`
3. Register in `QuizRegistry::with_defaults()`
