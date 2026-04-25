use crate::model::{Model, Page, Phase, PromptType, TimerState};
use crate::msg::Msg;
use crate::view::View;
use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEvent, KeyModifiers},
    execute,
    terminal::{Clear, ClearType, disable_raw_mode, enable_raw_mode},
};
use std::io::{self, Write, stdout};
use std::time::Duration;

pub struct TuiView;

impl View for TuiView {
    fn run(&mut self, mut model: Model, update_fn: fn(Msg, Model) -> Model) {
        // Enable raw mode and handle cleanup on exit
        if enable_raw_mode().is_err() {
            eprintln!("Failed to enable raw mode");
            return;
        }

        let _ = self.render(&model);

        while let Ok(has_event) = event::poll(Duration::from_secs(1)) {
            if has_event {
                if let Ok(Event::Key(KeyEvent {
                    code, modifiers, ..
                })) = event::read()
                {
                    // Ctrl-C or Ctrl-D to forcibly quit
                    if (code == KeyCode::Char('c') || code == KeyCode::Char('d'))
                        && modifiers.contains(KeyModifiers::CONTROL)
                    {
                        break;
                    }

                    match code {
                        KeyCode::Char(c) => {
                            // Quit cleanly on Timer page with 'q'
                            if c == 'q'
                                && model.page == Page::Timer
                                && model.input_buffer.is_empty()
                            {
                                break;
                            }
                            model = update_fn(Msg::InputChar(c), model);
                        }
                        KeyCode::Backspace => {
                            model = update_fn(Msg::Backspace, model);
                        }
                        KeyCode::Enter => {
                            model = update_fn(Msg::Enter, model);
                        }
                        KeyCode::Esc if model.page != Page::Timer => {
                            model = update_fn(Msg::Navigate(Page::Timer), model);
                        }
                        _ => {}
                    }
                    let _ = self.render(&model);
                }
            } else {
                // Timeout hit (1 second elapsed)
                model = update_fn(Msg::Tick, model);
                let _ = self.render(&model);
            }
        }

        let _ = disable_raw_mode();
        // Clear screen one last time on exit
        let mut stdout = stdout();
        let _ = execute!(stdout, Clear(ClearType::All), cursor::MoveTo(0, 0));
    }
}

impl Default for TuiView {
    fn default() -> Self {
        Self::new()
    }
}

impl TuiView {
    pub fn new() -> Self {
        Self
    }

    fn render(&self, model: &Model) -> io::Result<()> {
        let mut stdout = stdout();
        execute!(stdout, Clear(ClearType::All), cursor::MoveTo(0, 0))?;

        match &model.page {
            Page::Timer => self.render_timer(model, &mut stdout)?,
            Page::Settings => self.render_settings(model, &mut stdout)?,
            Page::Prompt(pt) => self.render_prompt(pt, model, &mut stdout)?,
        }

        stdout.flush()?;
        Ok(())
    }

    fn render_timer(&self, model: &Model, stdout: &mut io::Stdout) -> io::Result<()> {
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

        write!(stdout, "=== Pomodoro Timer ===\r\n")?;
        write!(stdout, "User      : {}\r\n", model.username)?;
        write!(stdout, "Phase     : {} ({})\r\n", phase_name, state_name)?;
        write!(stdout, "Time left : {:02}:{:02}\r\n", mins, secs)?;
        write!(stdout, "Sessions  : {}\r\n", model.sessions_completed)?;
        write!(stdout, "\r\n")?;
        write!(stdout, "p - Pause / Resume\r\n")?;
        write!(stdout, "s - Skip session\r\n")?;
        write!(stdout, "r - Reset timer\r\n")?;
        write!(stdout, "c - Settings\r\n")?;
        write!(stdout, "q - Quit\r\n")?;
        write!(stdout, ">>> {}", model.input_buffer)?;
        Ok(())
    }

    fn render_settings(&self, model: &Model, stdout: &mut io::Stdout) -> io::Result<()> {
        write!(stdout, "=== Settings ===\r\n")?;
        write!(stdout, "1. Username         : {}\r\n", model.username)?;
        write!(
            stdout,
            "2. Pomodoro (mins)  : {}\r\n",
            model.pomodoro_duration_mins
        )?;
        write!(
            stdout,
            "3. Short break      : {}\r\n",
            model.short_break_mins
        )?;
        write!(
            stdout,
            "4. Long break       : {}\r\n",
            model.long_break_mins
        )?;
        write!(stdout, "5. Auto start       : {}\r\n", model.auto_start)?;
        write!(stdout, "\r\n")?;
        write!(stdout, "s - Save & back\r\n")?;
        write!(stdout, "b - Back without saving\r\n")?;
        write!(stdout, ">>> {}", model.input_buffer)?;
        Ok(())
    }

    fn render_prompt(
        &self,
        pt: &PromptType,
        model: &Model,
        stdout: &mut io::Stdout,
    ) -> io::Result<()> {
        match pt {
            PromptType::Username => write!(stdout, "New username: ")?,
            PromptType::PomodoroDuration => write!(stdout, "Pomodoro duration (mins): ")?,
            PromptType::ShortBreak => write!(stdout, "Short break (mins): ")?,
            PromptType::LongBreak => write!(stdout, "Long break (mins): ")?,
        }
        write!(stdout, "{}", model.input_buffer)?;
        Ok(())
    }
}
