Proof of concept for the application of Elm architecture in Rust apps, written by Gemini.

Has concrete implementations in TUI, GUI and Dioxus, all sharing the same base UI architecture.

Usage:

```bash
# tui (crossterm)
cargo run --bin tui --features tui

# gui (fltk)
cargo run --bin gui --features gui

# dioxus
cargo run --bin dioxus_app --features dioxus-ui
```

I've been trying to use MVC in pwr-bot and tomo, and it has been a hellish experience.

MVC requires circular reference between the model and view, which is incompatible with Rust's memory model. I'm just glad I've found an UI architecture that is more performant, with separations of concerns that is less vague, and fits naturally with Rust's memory model due to the fact that each cycle holds ownership of the model.
