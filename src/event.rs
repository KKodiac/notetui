use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
use std::time::Duration;

#[derive(Debug)]
pub enum AppEvent {
    Key(KeyEvent),
    Tick,
}

pub fn poll_event() -> Result<Option<AppEvent>> {
    if event::poll(Duration::from_millis(100))? {
        match event::read()? {
            Event::Key(key) => return Ok(Some(AppEvent::Key(key))),
            _ => {}
        }
    }
    Ok(Some(AppEvent::Tick))
}

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Quit,
    MoveDown,
    MoveUp,
    Expand,
    Collapse,
    OpenNote,
    NewNote,
    NewFolder,
    Delete,
    Rename,
    Move,
    Search,
    SwitchFocus,
    SwitchVault,
    OpenExternal,
    Help,
    Confirm,
    Cancel,
    Char(char),
    Backspace,
}

pub fn key_to_action(key: KeyEvent, in_editor: bool, in_prompt: bool) -> Option<Action> {
    if in_prompt {
        return match key.code {
            KeyCode::Enter => Some(Action::Confirm),
            KeyCode::Esc => Some(Action::Cancel),
            KeyCode::Char(c) => Some(Action::Char(c)),
            KeyCode::Backspace => Some(Action::Backspace),
            _ => None,
        };
    }

    if in_editor {
        return match key.code {
            KeyCode::Esc => Some(Action::Cancel),
            _ => None, // textarea handles its own input
        };
    }

    match key.code {
        KeyCode::Char('q') => Some(Action::Quit),
        KeyCode::Char('j') | KeyCode::Down => Some(Action::MoveDown),
        KeyCode::Char('k') | KeyCode::Up => Some(Action::MoveUp),
        KeyCode::Char('l') | KeyCode::Right => Some(Action::Expand),
        KeyCode::Char('h') | KeyCode::Left => Some(Action::Collapse),
        KeyCode::Enter => Some(Action::OpenNote),
        KeyCode::Char('n') => Some(Action::NewNote),
        KeyCode::Char('N') => Some(Action::NewFolder),
        KeyCode::Char('d') => Some(Action::Delete),
        KeyCode::Char('r') => Some(Action::Rename),
        KeyCode::Char('m') => Some(Action::Move),
        KeyCode::Char('/') => Some(Action::Search),
        KeyCode::Tab => Some(Action::SwitchFocus),
        KeyCode::Char('v') => Some(Action::SwitchVault),
        KeyCode::Char('e') => Some(Action::OpenExternal),
        KeyCode::Char('?') => Some(Action::Help),
        KeyCode::Char('c') if key.modifiers == KeyModifiers::CONTROL => Some(Action::Quit),
        _ => None,
    }
}
