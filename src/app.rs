use gpui::prelude::*;
use gpui::*;
use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use crate::cli::Args;
use crate::persistence::{SqliteStore, UserStats};
use crate::quiz::geography::map_view;
use crate::quiz::{Quiz, QuizRegistry};

/// Application state shared across views
pub struct AppState {
    pub stats: UserStats,
    pub store: SqliteStore,
    pub registry: QuizRegistry,
    pub quiz_count: Option<usize>,
    pub category_filter: Option<String>,
    pub selected_quiz_types: HashSet<String>,
}

impl AppState {
    pub fn from_args(args: &Args) -> Self {
        let store = SqliteStore::new().expect("Failed to open database");
        let stats = store.load_stats().unwrap_or_default();
        let registry = QuizRegistry::with_defaults();

        // Default: all quiz types selected
        let selected_quiz_types: HashSet<String> = registry
            .generator_entries()
            .iter()
            .map(|(key, _)| key.clone())
            .collect();

        Self {
            stats,
            store,
            registry,
            quiz_count: args.random,
            category_filter: args.category.clone(),
            selected_quiz_types,
        }
    }

    pub fn record_answer(&mut self, question_id: &str, category: &str, correct: bool) {
        if let Err(e) = self.store.record_answer(question_id, category, correct) {
            eprintln!("Failed to record answer: {}", e);
        }
        // Reload stats after recording
        if let Ok(stats) = self.store.load_stats() {
            self.stats = stats;
        }
    }
}

/// Session state for an active quiz session
pub struct QuizSession {
    pub quizzes: Vec<Box<dyn Quiz>>,
    pub current_index: usize,
    pub correct_count: usize,
}

impl QuizSession {
    pub fn new(quizzes: Vec<Box<dyn Quiz>>) -> Self {
        Self {
            quizzes,
            current_index: 0,
            correct_count: 0,
        }
    }

    pub fn current_quiz(&self) -> Option<&dyn Quiz> {
        self.quizzes.get(self.current_index).map(|q| q.as_ref())
    }

    pub fn advance(&mut self) -> bool {
        self.current_index += 1;
        self.current_index < self.quizzes.len()
    }

    pub fn progress(&self) -> (usize, usize) {
        (self.current_index + 1, self.quizzes.len())
    }
}

/// Root application view that manages navigation between screens
pub struct BrainTrainApp {
    state: Arc<Mutex<AppState>>,
    session: Option<QuizSession>,
    current_view: CurrentView,
    /// Track wrong answers selected for current question (shown in red)
    wrong_selections: Vec<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum CurrentView {
    Main,
    Quiz,
    Results,
}

impl BrainTrainApp {
    pub fn new(args: &Args) -> Self {
        Self {
            state: Arc::new(Mutex::new(AppState::from_args(args))),
            session: None,
            current_view: CurrentView::Main,
            wrong_selections: Vec::new(),
        }
    }

    fn start_session(&mut self, cx: &mut Context<Self>) {
        let state = self.state.lock().unwrap();
        let count = state.quiz_count.unwrap_or(5);

        // Filter selected keys by category if a filter is set
        let selected_keys: Vec<String> = state.selected_quiz_types
            .iter()
            .filter(|key| {
                match &state.category_filter {
                    Some(cat) => key.starts_with(cat),
                    None => true,
                }
            })
            .cloned()
            .collect();

        // Don't start if no quiz types selected
        if selected_keys.is_empty() {
            drop(state);
            return;
        }

        let quizzes: Vec<_> = (0..count)
            .filter_map(|_| state.registry.random_quiz_from_keys(&selected_keys))
            .collect();

        drop(state);

        if !quizzes.is_empty() {
            self.session = Some(QuizSession::new(quizzes));
            self.current_view = CurrentView::Quiz;
            self.wrong_selections.clear();
            cx.notify();
        }
    }

    fn handle_answer(&mut self, selected: String, is_correct: bool, cx: &mut Context<Self>) {
        if let Some(ref mut session) = self.session {
            if let Some(quiz) = session.current_quiz() {
                let question_id = quiz.id().to_string();
                let category = quiz.category().to_string();

                if is_correct {
                    // Only count as correct if no wrong answers were selected
                    if self.wrong_selections.is_empty() {
                        session.correct_count += 1;
                    }

                    let mut state = self.state.lock().unwrap();
                    state.record_answer(&question_id, &category, true);
                    drop(state);

                    // Clear wrong selections and advance
                    self.wrong_selections.clear();
                    if !session.advance() {
                        self.current_view = CurrentView::Results;
                    }
                } else {
                    // Wrong answer: record failure and mark selection as wrong
                    if !self.wrong_selections.contains(&selected) {
                        let mut state = self.state.lock().unwrap();
                        state.record_answer(&question_id, &category, false);
                        drop(state);
                        self.wrong_selections.push(selected);
                    }
                }
            }
        }
        cx.notify();
    }

    fn back_to_main(&mut self, cx: &mut Context<Self>) {
        self.session = None;
        self.current_view = CurrentView::Main;
        // Reload stats when returning to main
        let mut state = self.state.lock().unwrap();
        if let Ok(stats) = state.store.load_stats() {
            state.stats = stats;
        }
        drop(state);
        cx.notify();
    }

    fn render_main(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.state.lock().unwrap();
        let stats = state.stats.clone();
        let quiz_count = state.quiz_count;
        let generator_entries = state.registry.generator_entries();
        let category_filter = state.category_filter.clone();
        let selected_types = state.selected_quiz_types.clone();
        let any_selected = !selected_types.is_empty();
        drop(state);

        // Build checkbox elements, filtered by category if specified
        let checkboxes: Vec<_> = generator_entries
            .into_iter()
            .filter(|(key, _)| {
                match &category_filter {
                    Some(cat) => key.starts_with(cat),
                    None => true,
                }
            })
            .map(|(key, label)| {
                let checked = selected_types.contains(&key);
                let key_for_id = key.clone();
                let key_for_handler = key.clone();

                div()
                    .id(SharedString::from(format!("checkbox-{}", key_for_id)))
                    .flex()
                    .items_center()
                    .gap_2()
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, cx| {
                            let mut state = this.state.lock().unwrap();
                            if state.selected_quiz_types.contains(&key_for_handler) {
                                state.selected_quiz_types.remove(&key_for_handler);
                            } else {
                                state.selected_quiz_types.insert(key_for_handler.clone());
                            }
                            drop(state);
                            cx.notify();
                        }),
                    )
                    .child(
                        div()
                            .w(px(20.0))
                            .h(px(20.0))
                            .rounded(px(4.0))
                            .border_1()
                            .border_color(rgb(0x666666))
                            .bg(if checked { rgb(0x4caf50) } else { rgb(0x2a2a2a) })
                            .flex()
                            .items_center()
                            .justify_center()
                            .when(checked, |el| {
                                el.child(
                                    div()
                                        .text_sm()
                                        .text_color(rgb(0xffffff))
                                        .child("✓"),
                                )
                            }),
                    )
                    .child(div().text_color(rgb(0xcccccc)).child(label))
            })
            .collect();

        div()
            .size_full()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .size_full()
                    .bg(rgb(0x1e1e1e))
                    .justify_center()
                    .items_center()
                    .gap_6()
                    .child(
                        div()
                            .text_3xl()
                            .text_color(rgb(0xffffff))
                            .child("Brain Train"),
                    )
                    .child(
                        div()
                            .text_color(rgb(0xaaaaaa))
                            .child("Train your brain with quizzes!"),
                    )
                    // Quiz type selection section
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .p_4()
                            .rounded_lg()
                            .bg(rgb(0x2a2a2a))
                            .child(
                                div()
                                    .text_lg()
                                    .text_color(rgb(0xcccccc))
                                    .child("Select Quiz Types"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .children(checkboxes),
                            ),
                    )
                    // Number of questions selector
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .p_4()
                            .rounded_lg()
                            .bg(rgb(0x2a2a2a))
                            .child(
                                div()
                                    .text_color(rgb(0xcccccc))
                                    .child("Number of Questions:"),
                            )
                            .child(
                                div()
                                    .id("decrement-btn")
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .w(px(32.0))
                                    .h(px(32.0))
                                    .rounded(px(4.0))
                                    .bg(rgb(0x3a3a3a))
                                    .hover(|style| style.bg(rgb(0x4a4a4a)))
                                    .cursor_pointer()
                                    .text_lg()
                                    .text_color(rgb(0xffffff))
                                    .child("-")
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _, _, cx| {
                                            let mut state = this.state.lock().unwrap();
                                            let current = state.quiz_count.unwrap_or(5);
                                            if current > 1 {
                                                state.quiz_count = Some(current - 1);
                                            }
                                            drop(state);
                                            cx.notify();
                                        }),
                                    ),
                            )
                            .child(
                                div()
                                    .w(px(48.0))
                                    .text_center()
                                    .text_xl()
                                    .text_color(rgb(0xffffff))
                                    .child(format!("{}", quiz_count.unwrap_or(5))),
                            )
                            .child(
                                div()
                                    .id("increment-btn")
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .w(px(32.0))
                                    .h(px(32.0))
                                    .rounded(px(4.0))
                                    .bg(rgb(0x3a3a3a))
                                    .hover(|style| style.bg(rgb(0x4a4a4a)))
                                    .cursor_pointer()
                                    .text_lg()
                                    .text_color(rgb(0xffffff))
                                    .child("+")
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _, _, cx| {
                                            let mut state = this.state.lock().unwrap();
                                            let current = state.quiz_count.unwrap_or(5);
                                            if current < 50 {
                                                state.quiz_count = Some(current + 1);
                                            }
                                            drop(state);
                                            cx.notify();
                                        }),
                                    ),
                            ),
                    )
                    // Stats section
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .p_4()
                            .rounded_lg()
                            .bg(rgb(0x2a2a2a))
                            .child(
                                div()
                                    .text_lg()
                                    .text_color(rgb(0xcccccc))
                                    .child("Your Statistics"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .gap_4()
                                    .child(self.render_stat_item("Total", stats.total_answered))
                                    .child(self.render_stat_item("Correct", stats.correct_answers))
                                    .child(self.render_stat_item(
                                        "Accuracy",
                                        format!("{:.1}%", stats.accuracy()),
                                    ))
                                    .child(self.render_stat_item("Streak", stats.current_streak))
                                    .child(self.render_stat_item("Best", stats.best_streak)),
                            ),
                    )
                    // Start button
                    .child(
                        div()
                            .id("start-button")
                            .flex()
                            .justify_center()
                            .items_center()
                            .px_6()
                            .py_3()
                            .mt_4()
                            .rounded_lg()
                            .bg(if any_selected { rgb(0x4caf50) } else { rgb(0x666666) })
                            .hover(|style| style.bg(rgb(0x66bb6a)))
                            .cursor_pointer()
                            .text_lg()
                            .text_color(rgb(0xffffff))
                            .child({
                                let n = quiz_count.unwrap_or(5);
                                format!("Start {} Quiz{}", n, if n == 1 { "" } else { "zes" })
                            })
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    this.start_session(cx);
                                }),
                            ),
                    ),
            )
    }

    fn render_stat_item(&self, label: &str, value: impl ToString) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .items_center()
            .p_2()
            .child(
                div()
                    .text_2xl()
                    .text_color(rgb(0x4fc3f7))
                    .child(value.to_string()),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(0x888888))
                    .child(label.to_string()),
            )
    }

    fn render_quiz(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(ref session) = self.session else {
            return div().child("No active session").into_any_element();
        };

        let Some(quiz) = session.current_quiz() else {
            return div().child("No quiz available").into_any_element();
        };

        // Check if this is a geography quiz
        if quiz.category() == "geography" {
            return self.render_geography_quiz(quiz, cx).into_any_element();
        }

        let question = quiz.question().to_string();
        let options = quiz.options();
        let correct_answer = quiz.correct_answer().to_string();
        let category = quiz.category().to_string();
        let progress = session.progress();
        let wrong_selections = self.wrong_selections.clone();

        div()
            .size_full()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .size_full()
                    .bg(rgb(0x1e1e1e))
                    .p_8()
                    .gap_4()
                    // Header
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .items_center()
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(rgb(0x888888))
                                    .child(format!("Category: {}", category)),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(rgb(0x888888))
                                    .child(format!("Question {} of {}", progress.0, progress.1)),
                            ),
                    )
                    // Question
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_grow()
                            .justify_center()
                            .items_center()
                            .gap_6()
                            .child(
                                div()
                                    .text_2xl()
                                    .text_color(rgb(0xffffff))
                                    .child(question),
                            )
                            // Options
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .w_full()
                                    .max_w(px(400.0))
                                    .children(options.into_iter().enumerate().map(|(i, opt)| {
                                        let opt_clone = opt.clone();
                                        let opt_for_handler = opt.clone();
                                        let correct = correct_answer.clone();
                                        let is_wrong = wrong_selections.contains(&opt);

                                        // Red background for wrong selections, normal for others
                                        let bg_color = if is_wrong {
                                            rgb(0xc62828) // Red
                                        } else {
                                            rgb(0x3a3a3a) // Normal gray
                                        };

                                        let hover_color = if is_wrong {
                                            rgb(0xc62828) // Stay red on hover
                                        } else {
                                            rgb(0x4a4a4a) // Normal hover
                                        };

                                        div()
                                            .id(SharedString::from(format!("option-{}", i)))
                                            .flex()
                                            .items_center()
                                            .px_4()
                                            .py_3()
                                            .rounded_lg()
                                            .bg(bg_color)
                                            .hover(move |style| style.bg(hover_color))
                                            .cursor_pointer()
                                            .text_color(rgb(0xffffff))
                                            .child(opt)
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(move |this, _, _, cx| {
                                                    let is_correct = opt_clone == correct;
                                                    this.handle_answer(opt_for_handler.clone(), is_correct, cx);
                                                }),
                                            )
                                    })),
                            ),
                    ),
            )
            .into_any_element()
    }

    fn render_geography_quiz(&self, quiz: &dyn Quiz, cx: &mut Context<Self>) -> impl IntoElement {
        let progress = self.session.as_ref().unwrap().progress();
        let options = quiz.options();
        let correct_answer = quiz.correct_answer().to_string();
        let wrong_selections = self.wrong_selections.clone();

        // Extract country code and quiz type from quiz ID
        // Formats: "geography_identify_{code}" or "geography_capital_{code}"
        let quiz_id = quiz.id();
        let (country_code, is_capital_quiz) = if let Some(code) =
            quiz_id.strip_prefix("geography_capital_")
        {
            (Some(code.to_uppercase()), true)
        } else if let Some(code) = quiz_id.strip_prefix("geography_identify_") {
            (Some(code.to_uppercase()), false)
        } else {
            (None, false)
        };

        // For capital quiz, get country name from world data
        let question_text = if is_capital_quiz {
            if let Some(ref code) = country_code {
                use crate::quiz::geography::world_data::WORLD_DATA;
                let world = &*WORLD_DATA;
                if let Some(country) = world.countries.get(code) {
                    format!("What is the capital of {}?", country.name)
                } else {
                    quiz.question().to_string()
                }
            } else {
                quiz.question().to_string()
            }
        } else {
            quiz.question().to_string()
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0x1e1e1e))
            .p_4()
            .gap_3()
            // Header
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(0x888888))
                            .child("Category: geography"),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(0x888888))
                            .child(format!("Question {} of {}", progress.0, progress.1)),
                    ),
            )
            // Map display area
            .child(
                div()
                    .flex_grow()
                    .w_full()
                    .min_h(px(200.0))
                    .rounded_lg()
                    .overflow_hidden()
                    .child(map_view::render_map(country_code.as_deref())),
            )
            // Question text
            .child(
                div()
                    .text_xl()
                    .text_color(rgb(0xffffff))
                    .text_center()
                    .py_2()
                    .child(question_text),
            )
            // 6 options in 2x3 grid
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .justify_center()
                    .w_full()
                    .children(options.into_iter().enumerate().map(|(i, opt)| {
                        let opt_clone = opt.clone();
                        let opt_for_handler = opt.clone();
                        let correct = correct_answer.clone();
                        let is_wrong = wrong_selections.contains(&opt);

                        let bg_color = if is_wrong {
                            rgb(0xc62828)
                        } else {
                            rgb(0x3a3a3a)
                        };

                        let hover_color = if is_wrong {
                            rgb(0xc62828)
                        } else {
                            rgb(0x4a4a4a)
                        };

                        div()
                            .id(SharedString::from(format!("geo-option-{}", i)))
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(180.0))
                            .px_3()
                            .py_2()
                            .rounded_lg()
                            .bg(bg_color)
                            .hover(move |style| style.bg(hover_color))
                            .cursor_pointer()
                            .text_color(rgb(0xffffff))
                            .text_sm()
                            .child(opt)
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _, _, cx| {
                                    let is_correct = opt_clone == correct;
                                    this.handle_answer(opt_for_handler.clone(), is_correct, cx);
                                }),
                            )
                    })),
            )
    }

    fn render_results(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let (correct, total) = self
            .session
            .as_ref()
            .map(|s| (s.correct_count, s.quizzes.len()))
            .unwrap_or((0, 0));

        let percentage = if total > 0 {
            (correct as f64 / total as f64) * 100.0
        } else {
            0.0
        };

        div()
            .size_full()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .size_full()
                    .bg(rgb(0x1e1e1e))
                    .justify_center()
                    .items_center()
                    .gap_6()
                    .child(
                        div()
                            .text_3xl()
                            .text_color(rgb(0xffffff))
                            .child("Session Complete!"),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .text_3xl()
                                    .text_color(rgb(0x4fc3f7))
                                    .child(format!("{}/{}", correct, total)),
                            )
                            .child(
                                div()
                                    .text_xl()
                                    .text_color(rgb(0xaaaaaa))
                                    .child(format!("{:.0}% correct", percentage)),
                            ),
                    )
                    // Buttons row
                    .child(
                        div()
                            .flex()
                            .gap_4()
                            .mt_4()
                            .child(
                                div()
                                    .id("back-button")
                                    .flex()
                                    .justify_center()
                                    .items_center()
                                    .px_6()
                                    .py_3()
                                    .rounded_lg()
                                    .bg(rgb(0x1976d2))
                                    .hover(|style| style.bg(rgb(0x2196f3)))
                                    .cursor_pointer()
                                    .text_lg()
                                    .text_color(rgb(0xffffff))
                                    .child("Back to Main")
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _, _, cx| {
                                            this.back_to_main(cx);
                                        }),
                                    ),
                            )
                            .child(
                                div()
                                    .id("quit-button")
                                    .flex()
                                    .justify_center()
                                    .items_center()
                                    .px_6()
                                    .py_3()
                                    .rounded_lg()
                                    .bg(rgb(0x666666))
                                    .hover(|style| style.bg(rgb(0x888888)))
                                    .cursor_pointer()
                                    .text_lg()
                                    .text_color(rgb(0xffffff))
                                    .child("Quit")
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|_, _, _, cx| {
                                            cx.quit();
                                        }),
                                    ),
                            ),
                    ),
            )
    }
}

impl Render for BrainTrainApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        match self.current_view {
            CurrentView::Main => self.render_main(cx).into_any_element(),
            CurrentView::Quiz => self.render_quiz(cx).into_any_element(),
            CurrentView::Results => self.render_results(cx).into_any_element(),
        }
    }
}
