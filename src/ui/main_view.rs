use gpui::prelude::*;
use gpui::*;

use crate::persistence::UserStats;

/// Main view showing welcome screen and stats summary
pub struct MainView {
    stats: UserStats,
    quiz_count: Option<usize>,
    on_start: Option<Box<dyn Fn(&mut Window, &mut Context<Self>) + 'static>>,
}

impl MainView {
    pub fn new(stats: UserStats, quiz_count: Option<usize>) -> Self {
        Self {
            stats,
            quiz_count,
            on_start: None,
        }
    }

    pub fn on_start(mut self, callback: impl Fn(&mut Window, &mut Context<Self>) + 'static) -> Self {
        self.on_start = Some(Box::new(callback));
        self
    }

    fn render_stats(&self) -> impl IntoElement {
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
                    .child(self.render_stat_item("Total Answered", self.stats.total_answered))
                    .child(self.render_stat_item("Correct", self.stats.correct_answers))
                    .child(self.render_stat_item(
                        "Accuracy",
                        format!("{:.1}%", self.stats.accuracy()),
                    ))
                    .child(self.render_stat_item("Current Streak", self.stats.current_streak))
                    .child(self.render_stat_item("Best Streak", self.stats.best_streak)),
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

    fn render_start_button(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let quiz_count = self.quiz_count;

        div()
            .id("start-button")
            .flex()
            .justify_center()
            .items_center()
            .px_6()
            .py_3()
            .mt_4()
            .rounded_lg()
            .bg(rgb(0x4caf50))
            .hover(|style| style.bg(rgb(0x66bb6a)))
            .cursor_pointer()
            .text_lg()
            .text_color(rgb(0xffffff))
            .child(match quiz_count {
                Some(n) => format!("Start {} Quiz{}", n, if n == 1 { "" } else { "zes" }),
                None => "Start Training".to_string(),
            })
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                if let Some(ref callback) = this.on_start {
                    callback(window, cx);
                }
            }))
    }
}

impl Render for MainView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
            .child(self.render_stats())
            .child(self.render_start_button(cx))
    }
}
