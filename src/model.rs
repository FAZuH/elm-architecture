use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq)]
pub enum TimerState {
    Running,
    Paused,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Phase {
    Work,
    ShortBreak,
    LongBreak,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PromptType {
    Username,
    PomodoroDuration,
    ShortBreak,
    LongBreak,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Page {
    Timer,
    Settings,
    Prompt(PromptType),
}

#[derive(Debug, Clone)]
pub struct Model {
    pub username: String,
    pub pomodoro_duration_mins: u32,
    pub short_break_mins: u32,
    pub long_break_mins: u32,
    pub auto_start: bool,
    pub page: Page,
    pub timer_state: TimerState,
    pub phase: Phase,
    pub remaining_secs: u32,
    pub sessions_completed: u32,
    pub input_buffer: String,
}

impl Model {
    pub fn init() -> Self {
        let mut model = Self {
            username: String::from("user"),
            pomodoro_duration_mins: 25,
            short_break_mins: 5,
            long_break_mins: 15,
            auto_start: false,
            page: Page::Timer,
            timer_state: TimerState::Paused,
            phase: Phase::Work,
            remaining_secs: 25 * 60,
            sessions_completed: 0,
            input_buffer: String::new(),
        };
        model.load();
        if model.auto_start {
            model.timer_state = TimerState::Running;
        }
        model
    }

    pub fn config_path() -> PathBuf {
        PathBuf::from("data").join(".pomodoro.conf")
    }

    pub fn load(&mut self) {
        let Ok(contents) = fs::read_to_string(Self::config_path()) else {
            return;
        };
        for line in contents.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let key = key.trim();
            let value = value.trim();
            match key {
                "username" => self.username = value.to_string(),
                "pomodoro_duration_mins" => {
                    if let Ok(v) = value.parse() {
                        self.pomodoro_duration_mins = v;
                    }
                }
                "short_break_mins" => {
                    if let Ok(v) = value.parse() {
                        self.short_break_mins = v;
                    }
                }
                "long_break_mins" => {
                    if let Ok(v) = value.parse() {
                        self.long_break_mins = v;
                    }
                }
                "auto_start" => {
                    self.auto_start = value.eq_ignore_ascii_case("true");
                }
                _ => {}
            }
        }
        self.remaining_secs = self.pomodoro_duration_mins * 60;
    }

    pub fn save(&self) {
        let contents = format!(
            "# Pomodoro config\nusername = {}\npomodoro_duration_mins = {}\nshort_break_mins = {}\nlong_break_mins = {}\nauto_start = {}\n",
            self.username,
            self.pomodoro_duration_mins,
            self.short_break_mins,
            self.long_break_mins,
            self.auto_start
        );
        let _ = fs::write(Self::config_path(), contents);
    }
}
