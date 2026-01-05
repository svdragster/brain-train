use gpui::prelude::*;
use gpui::*;

use crate::quiz::Quiz;

/// State of the quiz answer
#[derive(Clone, PartialEq)]
pub enum AnswerState {
    Unanswered,
    Correct,
    Incorrect(String),
}

/// View for displaying a single quiz question
pub struct QuizView {
    question: String,
    options: Vec<String>,
    correct_answer: String,
    category: String,
    answer_state: AnswerState,
    selected_answer: Option<String>,
    progress: (usize, usize),
    on_answer: Option<Box<dyn Fn(bool, &mut Window, &mut Context<Self>) + 'static>>,
    on_next: Option<Box<dyn Fn(&mut Window, &mut Context<Self>) + 'static>>,
}

impl QuizView {
    pub fn from_quiz(quiz: &dyn Quiz, progress: (usize, usize)) -> Self {
        Self {
            question: quiz.question().to_string(),
            options: quiz.options(),
            correct_answer: quiz.correct_answer().to_string(),
            category: quiz.category().to_string(),
            answer_state: AnswerState::Unanswered,
            selected_answer: None,
            progress,
            on_answer: None,
            on_next: None,
        }
    }

    pub fn on_answer(mut self, callback: impl Fn(bool, &mut Window, &mut Context<Self>) + 'static) -> Self {
        self.on_answer = Some(Box::new(callback));
        self
    }

    pub fn on_next(mut self, callback: impl Fn(&mut Window, &mut Context<Self>) + 'static) -> Self {
        self.on_next = Some(Box::new(callback));
        self
    }

    fn handle_answer(&mut self, answer: String, window: &mut Window, cx: &mut Context<Self>) {
        if self.answer_state != AnswerState::Unanswered {
            return;
        }

        let is_correct = answer == self.correct_answer;
        self.selected_answer = Some(answer);
        self.answer_state = if is_correct {
            AnswerState::Correct
        } else {
            AnswerState::Incorrect(self.correct_answer.clone())
        };

        if let Some(ref callback) = self.on_answer {
            callback(is_correct, window, cx);
        }

        cx.notify();
    }

    fn handle_next(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(ref callback) = self.on_next {
            callback(window, cx);
        }
    }

    fn render_option(&self, option: String, cx: &mut Context<Self>) -> impl IntoElement {
        let is_selected = self.selected_answer.as_ref() == Some(&option);
        let is_correct_answer = option == self.correct_answer;
        let is_answered = self.answer_state != AnswerState::Unanswered;

        let bg_color = if is_answered {
            if is_correct_answer {
                rgb(0x2e7d32)
            } else if is_selected {
                rgb(0xc62828)
            } else {
                rgb(0x3a3a3a)
            }
        } else {
            rgb(0x3a3a3a)
        };

        let hover_color = if is_answered {
            bg_color
        } else {
            rgb(0x4a4a4a)
        };

        let option_clone = option.clone();

        let mut el = div()
            .id(SharedString::from(format!("option-{}", option)))
            .flex()
            .items_center()
            .px_4()
            .py_3()
            .rounded_lg()
            .bg(bg_color)
            .hover(|style| style.bg(hover_color))
            .cursor(if is_answered {
                CursorStyle::Arrow
            } else {
                CursorStyle::PointingHand
            })
            .text_color(rgb(0xffffff))
            .child(option);

        if !is_answered {
            el = el.on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                this.handle_answer(option_clone.clone(), window, cx);
            }));
        }

        el
    }

    fn render_next_button(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let is_last = self.progress.0 >= self.progress.1;

        div()
            .id("next-button")
            .flex()
            .justify_center()
            .items_center()
            .px_6()
            .py_3()
            .mt_4()
            .rounded_lg()
            .bg(rgb(0x1976d2))
            .hover(|style| style.bg(rgb(0x2196f3)))
            .cursor_pointer()
            .text_color(rgb(0xffffff))
            .child(if is_last { "Finish" } else { "Next" })
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                this.handle_next(window, cx);
            }))
    }

    fn render_feedback(&self) -> impl IntoElement {
        match &self.answer_state {
            AnswerState::Unanswered => div(),
            AnswerState::Correct => div()
                .p_4()
                .rounded_lg()
                .bg(rgb(0x1b5e20))
                .text_color(rgb(0xffffff))
                .child("Correct!"),
            AnswerState::Incorrect(correct) => div()
                .p_4()
                .rounded_lg()
                .bg(rgb(0xb71c1c))
                .text_color(rgb(0xffffff))
                .child(format!("Incorrect! The answer was: {}", correct)),
        }
    }
}

impl Render for QuizView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let options = self.options.clone();
        let show_next = self.answer_state != AnswerState::Unanswered;

        let mut content = div()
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
                    .text_center()
                    .child(self.question.clone()),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .w_full()
                    .max_w(px(400.0))
                    .children(
                        options
                            .into_iter()
                            .map(|opt| self.render_option(opt, cx)),
                    ),
            )
            .child(self.render_feedback());

        if show_next {
            content = content.child(self.render_next_button(cx));
        }

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(0x1e1e1e))
            .p_8()
            .gap_4()
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(0x888888))
                            .child(format!("Category: {}", self.category)),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(0x888888))
                            .child(format!(
                                "Question {} of {}",
                                self.progress.0, self.progress.1
                            )),
                    ),
            )
            .child(content)
    }
}
