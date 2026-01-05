mod app;
mod cli;
mod persistence;
mod quiz;
mod ui;

use app::BrainTrainApp;
use cli::Args;
use gpui::*;
use persistence::SqliteStore;

fn main() {
    let args = Args::parse_args();

    // If stats-only mode, print stats and exit
    if args.stats {
        print_stats();
        return;
    }

    // Start the GPUI application
    Application::new().run(move |cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1024.0), px(768.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_cx| BrainTrainApp::new(&args)),
        )
        .unwrap();
    });
}

fn print_stats() {
    let store = match SqliteStore::new() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Failed to open database: {}", e);
            return;
        }
    };

    match store.load_stats() {
        Ok(stats) => {
            println!("Brain Train Statistics");
            println!("======================");
            println!("Total Answered:  {}", stats.total_answered);
            println!("Correct Answers: {}", stats.correct_answers);
            println!("Accuracy:        {:.1}%", stats.accuracy());
            println!("Current Streak:  {}", stats.current_streak);
            println!("Best Streak:     {}", stats.best_streak);

            if !stats.category_stats.is_empty() {
                println!("\nBy Category:");
                for (cat, cat_stats) in &stats.category_stats {
                    println!(
                        "  {}: {}/{} ({:.1}%)",
                        cat,
                        cat_stats.correct_answers,
                        cat_stats.total_answered,
                        cat_stats.accuracy()
                    );
                }
            }

            if let Some(last) = stats.last_played {
                println!("\nLast Played: {}", last.format("%Y-%m-%d %H:%M"));
            }

            // Show questions due for review
            if let Ok(due) = store.get_due_questions(5, None) {
                if !due.is_empty() {
                    println!("\nQuestions Due for Review:");
                    for q in due {
                        println!(
                            "  {} - {}/{} correct ({:.0}%), due since {}",
                            q.question_id,
                            q.times_correct,
                            q.times_correct + q.times_wrong,
                            q.accuracy(),
                            q.next_review_due.format("%Y-%m-%d")
                        );
                    }
                }
            }

            // Show worst performing questions
            if let Ok(worst) = store.get_worst_questions(5, None) {
                if !worst.is_empty() {
                    println!("\nHardest Questions:");
                    for q in worst {
                        println!(
                            "  {} - {}/{} correct ({:.0}%)",
                            q.question_id,
                            q.times_correct,
                            q.times_correct + q.times_wrong,
                            q.accuracy()
                        );
                    }
                }
            }
        }
        Err(e) => {
            eprintln!("Failed to load stats: {}", e);
        }
    }
}
