use crate::model::Page;

#[derive(Debug, Clone)]
pub enum Msg {
    Navigate(Page),
    TogglePause,
    SkipSession,
    Tick,
    ResetTimer,
    SetUsername(String),
    SetPomodoroDuration(u32),
    SetShortBreak(u32),
    SetLongBreak(u32),
    ToggleAutoStart,
    SaveSettings,

    // Raw Input events
    InputChar(char),
    Backspace,
    Enter,
    SetInputBuffer(String),
}
