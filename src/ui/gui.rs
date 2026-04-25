use crate::model::{Model, Page, Phase, PromptType, TimerState};
use crate::msg::Msg;
use crate::view::View;
use fltk::{
    app,
    button::Button,
    enums::{Color, Font},
    frame::Frame,
    group::Pack,
    input::Input,
    prelude::*,
    window::Window,
};

pub struct GuiView;

impl View for GuiView {
    fn run(&mut self, mut model: Model, update_fn: fn(Msg, Model) -> Model) {
        let app = app::App::default();
        let mut win = Window::new(100, 100, 400, 500, "Pomodoro Timer");
        win.set_color(Color::White);

        let (s, r) = app::channel::<Msg>();

        app::add_timeout3(1.0, {
            let s_tick = s;
            move |handle| {
                s_tick.send(Msg::Tick);
                app::repeat_timeout3(1.0, handle);
            }
        });

        let mut pack = Pack::new(10, 10, 380, 480, "");
        pack.set_spacing(10);
        pack.end();

        win.end();
        win.show();

        self.render(&mut pack, &model, s);

        while app.wait() {
            if let Some(msg) = r.recv() {
                model = update_fn(msg, model);
                self.render(&mut pack, &model, s);
            }
        }
    }
}

impl Default for GuiView {
    fn default() -> Self {
        Self::new()
    }
}

impl GuiView {
    pub fn new() -> Self {
        Self
    }

    fn render(&self, pack: &mut Pack, model: &Model, sender: app::Sender<Msg>) {
        pack.clear();
        pack.begin();

        match &model.page {
            Page::Timer => {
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

                let mut title = Frame::new(0, 0, 400, 40, "=== Pomodoro Timer ===");
                title.set_label_font(Font::HelveticaBold);

                let mut info = Frame::new(0, 0, 400, 100, "");
                info.set_label(&format!(
                    "User: {}\nPhase: {} ({})\nTime left: {:02}:{:02}\nSessions: {}",
                    model.username, phase_name, state_name, mins, secs, model.sessions_completed
                ));

                let mut btn_pause = Button::new(0, 0, 400, 30, "Pause / Resume");
                let mut btn_skip = Button::new(0, 0, 400, 30, "Skip session");
                let mut btn_reset = Button::new(0, 0, 400, 30, "Reset timer");
                let mut btn_settings = Button::new(0, 0, 400, 30, "Settings");
                let mut btn_quit = Button::new(0, 0, 400, 30, "Quit");

                let s1 = sender;
                btn_pause.set_callback(move |_| s1.send(Msg::TogglePause));
                let s2 = sender;
                btn_skip.set_callback(move |_| s2.send(Msg::SkipSession));
                let s3 = sender;
                btn_reset.set_callback(move |_| s3.send(Msg::ResetTimer));
                let s4 = sender;
                btn_settings.set_callback(move |_| s4.send(Msg::Navigate(Page::Settings)));
                btn_quit.set_callback(move |_| app::quit());
            }
            Page::Settings => {
                let mut title = Frame::new(0, 0, 400, 40, "=== Settings ===");
                title.set_label_font(Font::HelveticaBold);

                let mut btn_user = Button::new(0, 0, 400, 30, "");
                btn_user.set_label(&format!("1. Username: {}", model.username));
                let mut btn_pomo = Button::new(0, 0, 400, 30, "");
                btn_pomo.set_label(&format!(
                    "2. Pomodoro (mins): {}",
                    model.pomodoro_duration_mins
                ));
                let mut btn_short = Button::new(0, 0, 400, 30, "");
                btn_short.set_label(&format!("3. Short break: {}", model.short_break_mins));
                let mut btn_long = Button::new(0, 0, 400, 30, "");
                btn_long.set_label(&format!("4. Long break: {}", model.long_break_mins));
                let mut btn_auto = Button::new(0, 0, 400, 30, "");
                btn_auto.set_label(&format!("5. Auto start: {}", model.auto_start));

                let mut btn_save = Button::new(0, 0, 400, 30, "Save & back");
                let mut btn_back = Button::new(0, 0, 400, 30, "Back without saving");

                let s1 = sender;
                btn_user.set_callback(move |_| {
                    s1.send(Msg::Navigate(Page::Prompt(PromptType::Username)))
                });
                let s2 = sender;
                btn_pomo.set_callback(move |_| {
                    s2.send(Msg::Navigate(Page::Prompt(PromptType::PomodoroDuration)))
                });
                let s3 = sender;
                btn_short.set_callback(move |_| {
                    s3.send(Msg::Navigate(Page::Prompt(PromptType::ShortBreak)))
                });
                let s4 = sender;
                btn_long.set_callback(move |_| {
                    s4.send(Msg::Navigate(Page::Prompt(PromptType::LongBreak)))
                });
                let s5 = sender;
                btn_auto.set_callback(move |_| s5.send(Msg::ToggleAutoStart));
                let s6 = sender;
                btn_save.set_callback(move |_| s6.send(Msg::SaveSettings));
                let s7 = sender;
                btn_back.set_callback(move |_| s7.send(Msg::Navigate(Page::Timer)));
            }
            Page::Prompt(pt) => {
                let label = match pt {
                    PromptType::Username => "New username:",
                    PromptType::PomodoroDuration => "Pomodoro duration (mins):",
                    PromptType::ShortBreak => "Short break (mins):",
                    PromptType::LongBreak => "Long break (mins):",
                };

                let mut frame = Frame::new(0, 0, 400, 40, "");
                frame.set_label(label);

                let mut input = Input::new(0, 0, 400, 30, "");
                input.set_value(&model.input_buffer);

                let s1 = sender;
                input.set_trigger(fltk::enums::CallbackTrigger::Changed);
                input.set_callback(move |i| {
                    s1.send(Msg::SetInputBuffer(i.value()));
                });

                let mut btn_ok = Button::new(0, 0, 400, 30, "OK");
                let s2 = sender;
                btn_ok.set_callback(move |_| {
                    s2.send(Msg::Enter);
                });

                let mut btn_cancel = Button::new(0, 0, 400, 30, "Cancel");
                let s3 = sender;
                btn_cancel.set_callback(move |_| {
                    s3.send(Msg::Navigate(Page::Settings));
                });
            }
        }

        pack.end();
        app::redraw();
    }
}
