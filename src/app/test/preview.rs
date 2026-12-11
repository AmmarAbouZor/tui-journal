use crossterm::event::{KeyCode, KeyModifiers};
use ratatui::{
    Terminal,
    backend::TestBackend,
    style::{Color, Modifier},
};

use super::create_default_app;
use crate::app::{
    UIComponents,
    keymap::Input,
    ui::{ControlType, Styles},
};

#[tokio::test]
async fn focused_preview_scrolls_wrapped_text_without_editing_source() {
    let mut app = create_default_app();
    app.load_entries().await.unwrap();
    app.state.full_screen = true;
    app.current_entry_id = Some(0);
    let words = ('a'..='z')
        .map(|c| c.to_string().repeat(35))
        .collect::<Vec<_>>();
    let source = format!("**[{}](url)** {}", words[0], words[1..].join(" "));
    app.update_current_entry_content(source.clone())
        .await
        .unwrap();

    let mut styles = Styles::default();
    styles.markdown.link.fg = Some(Color::Magenta);
    let mut ui = UIComponents::new(styles);
    ui.set_current_entry(Some(0), &mut app);
    let mut terminal = Terminal::new(TestBackend::new(42, 14)).unwrap();
    let key = |code| Input::new(code, KeyModifiers::NONE);
    for code in [KeyCode::Char('p'), KeyCode::Tab] {
        ui.handle_input(&key(code), &mut app).await.unwrap();
    }
    let frame = terminal.draw(|f| ui.render_ui(f, &app)).unwrap();
    let first = &frame.buffer[(1, 1)];
    assert_eq!(first.symbol(), "a");
    assert_eq!(frame.buffer[(41, 1)].symbol(), "▲");
    assert_eq!(first.fg, Color::Magenta);
    assert!(
        first
            .modifier
            .contains(Modifier::BOLD | Modifier::UNDERLINED)
    );
    let second = &frame.buffer[(1, 2)];
    assert_eq!(second.symbol(), "b");
    assert_ne!(second.fg, Color::Magenta);
    assert!(
        !second
            .modifier
            .intersects(Modifier::BOLD | Modifier::UNDERLINED)
    );

    ui.handle_input(&key(KeyCode::Down), &mut app)
        .await
        .unwrap();
    let frame = terminal.draw(|f| ui.render_ui(f, &app)).unwrap();
    assert_eq!(frame.buffer[(1, 1)].symbol(), "b");

    // Editor commands must not mutate the underlying buffer while preview has focus.
    for code in [KeyCode::Char('x'), KeyCode::Enter, KeyCode::Char('!')] {
        ui.handle_input(&key(code), &mut app).await.unwrap();
    }
    let save = Input::new(KeyCode::Char('s'), KeyModifiers::CONTROL);
    ui.handle_input(&save, &mut app).await.unwrap();
    assert_eq!(
        app.get_current_entry().unwrap().content,
        format!("{source}!")
    );
}

#[tokio::test]
async fn closing_preview_restores_normal_mode_paste() {
    let mut app = create_default_app();
    app.load_entries().await.unwrap();
    let mut ui = UIComponents::new(Default::default());
    ui.set_current_entry(Some(0), &mut app);

    // Yank the last character, visit the preview, then paste in the editor.
    for code in [
        KeyCode::Tab,
        KeyCode::Char('v'),
        KeyCode::Char('h'),
        KeyCode::Char('y'),
        KeyCode::Esc,
        KeyCode::Char('p'),
        KeyCode::Tab,
        KeyCode::Char('p'),
        KeyCode::Char('p'),
        KeyCode::Char('s'),
    ] {
        ui.handle_input(&Input::new(code, KeyModifiers::NONE), &mut app)
            .await
            .unwrap();
    }
    assert_eq!(app.get_current_entry().unwrap().content, "Content 11");
}

#[tokio::test]
async fn preview_exit_shortcuts_restore_list_focus() {
    let mut app = create_default_app();
    app.load_entries().await.unwrap();
    let mut ui = UIComponents::new(Default::default());
    ui.set_current_entry(Some(0), &mut app);
    ui.handle_input(
        &Input::new(KeyCode::Char('p'), KeyModifiers::NONE),
        &mut app,
    )
    .await
    .unwrap();

    for exit in [
        Input::new(KeyCode::Esc, KeyModifiers::NONE),
        Input::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
        Input::new(KeyCode::Char('['), KeyModifiers::CONTROL),
    ] {
        ui.handle_input(&Input::new(KeyCode::Tab, KeyModifiers::NONE), &mut app)
            .await
            .unwrap();
        ui.handle_input(&exit, &mut app).await.unwrap();
        assert_eq!(ui.active_control, ControlType::EntriesList);
    }
}
