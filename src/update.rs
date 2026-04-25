use crate::model::{Model, Page, Phase, PromptType, TimerState};
use crate::msg::Msg;

pub fn update(msg: Msg, mut model: Model) -> Model {
    match msg {
        Msg::Navigate(page) => {
            model.page = page;
            model.input_buffer.clear();
            model
        }

        Msg::TogglePause => {
            model.timer_state = match model.timer_state {
                TimerState::Running => TimerState::Paused,
                TimerState::Paused => TimerState::Running,
            };
            model
        }

        Msg::SkipSession => finish_current_phase(model),

        Msg::Tick => {
            if model.timer_state == TimerState::Running && model.remaining_secs > 0 {
                model.remaining_secs -= 1;
                if model.remaining_secs == 0 {
                    model = finish_current_phase(model);
                }
            }
            model
        }

        Msg::ResetTimer => {
            model.phase = Phase::Work;
            model.timer_state = TimerState::Paused;
            model.remaining_secs = model.pomodoro_duration_mins * 60;
            model
        }

        Msg::SetUsername(name) => {
            model.username = name;
            model.page = Page::Settings;
            model.input_buffer.clear();
            model
        }
        Msg::SetPomodoroDuration(mins) => {
            model.pomodoro_duration_mins = mins;
            if model.phase == Phase::Work && model.timer_state != TimerState::Running {
                model.remaining_secs = mins * 60;
            }
            model.page = Page::Settings;
            model.input_buffer.clear();
            model
        }
        Msg::SetShortBreak(mins) => {
            model.short_break_mins = mins;
            model.page = Page::Settings;
            model.input_buffer.clear();
            model
        }
        Msg::SetLongBreak(mins) => {
            model.long_break_mins = mins;
            model.page = Page::Settings;
            model.input_buffer.clear();
            model
        }
        Msg::ToggleAutoStart => {
            model.auto_start = !model.auto_start;
            model
        }
        Msg::SaveSettings => {
            model.save();
            model.page = Page::Timer;
            model.input_buffer.clear();
            model
        }

        // Input buffering
        Msg::SetInputBuffer(buf) => {
            model.input_buffer = buf;
            model
        }
        Msg::InputChar(c) => {
            model.input_buffer.push(c);
            model
        }
        Msg::Backspace => {
            model.input_buffer.pop();
            model
        }
        Msg::Enter => {
            let input = model.input_buffer.trim().to_string();
            model.input_buffer.clear();

            match &model.page {
                Page::Timer => match input.as_str() {
                    "p" => update(Msg::TogglePause, model),
                    "s" => update(Msg::SkipSession, model),
                    "r" => update(Msg::ResetTimer, model),
                    "c" => update(Msg::Navigate(Page::Settings), model),
                    _ => model, // Invalid command on Timer page
                },
                Page::Settings => match input.as_str() {
                    "1" => update(Msg::Navigate(Page::Prompt(PromptType::Username)), model),
                    "2" => update(
                        Msg::Navigate(Page::Prompt(PromptType::PomodoroDuration)),
                        model,
                    ),
                    "3" => update(Msg::Navigate(Page::Prompt(PromptType::ShortBreak)), model),
                    "4" => update(Msg::Navigate(Page::Prompt(PromptType::LongBreak)), model),
                    "5" => update(Msg::ToggleAutoStart, model),
                    "s" => update(Msg::SaveSettings, model),
                    "b" => update(Msg::Navigate(Page::Timer), model),
                    _ => model, // Invalid command on Settings page
                },
                Page::Prompt(pt) => match pt {
                    PromptType::Username => update(Msg::SetUsername(input), model),
                    PromptType::PomodoroDuration => {
                        if let Ok(val) = input.parse() {
                            update(Msg::SetPomodoroDuration(val), model)
                        } else {
                            update(Msg::Navigate(Page::Settings), model)
                        }
                    }
                    PromptType::ShortBreak => {
                        if let Ok(val) = input.parse() {
                            update(Msg::SetShortBreak(val), model)
                        } else {
                            update(Msg::Navigate(Page::Settings), model)
                        }
                    }
                    PromptType::LongBreak => {
                        if let Ok(val) = input.parse() {
                            update(Msg::SetLongBreak(val), model)
                        } else {
                            update(Msg::Navigate(Page::Settings), model)
                        }
                    }
                },
            }
        }
    }
}

fn finish_current_phase(mut model: Model) -> Model {
    match model.phase {
        Phase::Work => {
            model.sessions_completed += 1;
            model.phase = if model.sessions_completed.is_multiple_of(4) {
                Phase::LongBreak
            } else {
                Phase::ShortBreak
            };
            model.remaining_secs = match model.phase {
                Phase::LongBreak => model.long_break_mins * 60,
                _ => model.short_break_mins * 60,
            };
        }
        Phase::ShortBreak | Phase::LongBreak => {
            model.phase = Phase::Work;
            model.remaining_secs = model.pomodoro_duration_mins * 60;
        }
    }

    model.timer_state = if model.auto_start {
        TimerState::Running
    } else {
        TimerState::Paused
    };

    model
}
