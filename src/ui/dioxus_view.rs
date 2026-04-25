use crate::model::{Model, Page, Phase, PromptType, TimerState};
use crate::msg::Msg;
use crate::view::View;
use dioxus::prelude::*;
use std::sync::Mutex;
use std::time::Duration;

static INITIAL_MODEL: Mutex<Option<Model>> = Mutex::new(None);
static UPDATE_FN: Mutex<Option<fn(Msg, Model) -> Model>> = Mutex::new(None);

pub struct DioxusView;

impl Default for DioxusView {
    fn default() -> Self {
        Self::new()
    }
}

impl DioxusView {
    pub fn new() -> Self {
        Self
    }
}

impl View for DioxusView {
    fn run(&mut self, model: Model, update_fn: fn(Msg, Model) -> Model) {
        *INITIAL_MODEL.lock().unwrap() = Some(model);
        *UPDATE_FN.lock().unwrap() = Some(update_fn);

        dioxus::launch(app);
    }
}

fn app() -> Element {
    let mut state = use_signal(|| {
        INITIAL_MODEL
            .lock()
            .unwrap()
            .take()
            .expect("Model not initialized")
    });

    let update_fn = *UPDATE_FN
        .lock()
        .unwrap()
        .as_ref()
        .expect("Update fn not initialized");

    let mut dispatch = move |msg: Msg| {
        let current_model = state.read().clone();
        let new_model = update_fn(msg, current_model);
        state.set(new_model);
    };

    // Ticker
    use_future(move || async move {
        loop {
            tokio::time::sleep(Duration::from_secs(1)).await;
            dispatch(Msg::Tick);
        }
    });

    let page = state.read().page.clone();

    match page {
        Page::Timer => {
            let model = state.read();
            let mins = model.remaining_secs / 60;
            let secs = model.remaining_secs % 60;
            let phase_name = match model.phase {
                Phase::Work => "Work",
                Phase::ShortBreak => "Short Break",
                Phase::LongBreak => "Long Break",
            };
            let state_name = match model.timer_state {
                TimerState::Running => "Running",
                TimerState::Paused => "Paused",
            };

            rsx! {
                div {
                    padding: "20px",
                    font_family: "sans-serif",
                    h1 { "=== Pomodoro Timer ===" }
                    p { "User: {model.username}" }
                    p { "Phase: {phase_name} ({state_name})" }
                    p { "Time left: {mins:02}:{secs:02}" }
                    p { "Sessions: {model.sessions_completed}" }
                    br {}
                    button { onclick: move |_| dispatch(Msg::TogglePause), "Pause / Resume" }
                    br {}
                    button { onclick: move |_| dispatch(Msg::SkipSession), "Skip session" }
                    br {}
                    button { onclick: move |_| dispatch(Msg::ResetTimer), "Reset timer" }
                    br {}
                    button { onclick: move |_| dispatch(Msg::Navigate(Page::Settings)), "Settings" }
                    br {}
                    button { onclick: move |_| -> () { std::process::exit(0) }, "Quit" }
                }
            }
        }
        Page::Settings => {
            let model = state.read();
            rsx! {
                div {
                    padding: "20px",
                    font_family: "sans-serif",
                    h1 { "=== Settings ===" }
                    button { onclick: move |_| dispatch(Msg::Navigate(Page::Prompt(PromptType::Username))), "1. Username: {model.username}" }
                    br {}
                    button { onclick: move |_| dispatch(Msg::Navigate(Page::Prompt(PromptType::PomodoroDuration))), "2. Pomodoro (mins): {model.pomodoro_duration_mins}" }
                    br {}
                    button { onclick: move |_| dispatch(Msg::Navigate(Page::Prompt(PromptType::ShortBreak))), "3. Short break: {model.short_break_mins}" }
                    br {}
                    button { onclick: move |_| dispatch(Msg::Navigate(Page::Prompt(PromptType::LongBreak))), "4. Long break: {model.long_break_mins}" }
                    br {}
                    button { onclick: move |_| dispatch(Msg::ToggleAutoStart), "5. Auto start: {model.auto_start}" }
                    br {}
                    br {}
                    button { onclick: move |_| dispatch(Msg::SaveSettings), "Save & back" }
                    br {}
                    button { onclick: move |_| dispatch(Msg::Navigate(Page::Timer)), "Back without saving" }
                }
            }
        }
        Page::Prompt(pt) => {
            let label = match pt {
                PromptType::Username => "New username:",
                PromptType::PomodoroDuration => "Pomodoro duration (mins):",
                PromptType::ShortBreak => "Short break (mins):",
                PromptType::LongBreak => "Long break (mins):",
            };
            let input_val = state.read().input_buffer.clone();

            rsx! {
                div {
                    padding: "20px",
                    font_family: "sans-serif",
                    h2 { "{label}" }
                    input {
                        value: "{input_val}",
                        autofocus: "true",
                        oninput: move |e| dispatch(Msg::SetInputBuffer(e.value())),
                        onkeydown: move |e| {
                            if e.key().to_string() == "Enter" {
                                dispatch(Msg::Enter);
                            }
                        }
                    }
                    br {}
                    button { onclick: move |_| dispatch(Msg::Enter), "OK" }
                    br {}
                    button { onclick: move |_| dispatch(Msg::Navigate(Page::Settings)), "Cancel" }
                }
            }
        }
    }
}
