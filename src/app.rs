use anyhow::Result;
use crossterm::{
    event::KeyModifiers,
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend, style::{Color, Modifier, Style}};
use std::{io, path::PathBuf, process::Command};
use tui_textarea::TextArea;
use crate::vim::{Transition as VimTransition, Vim, VimMode};

use crate::{
    config::Config,
    event::{AppEvent, Action, key_to_action, poll_event},
    ui,
    vault::Vault,
};

#[derive(Debug, Clone, PartialEq)]
pub enum Focus {
    Sidebar,
    Editor,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Mode {
    Normal,
    Editing,
    Prompt(PromptKind),
    Search,
    Help,
    MoveSelect,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PromptKind {
    NewNote,
    NewFolder,
    Rename,
    Delete,
    VaultPath,
}

pub struct App {
    pub config: Config,
    pub vault: Option<Vault>,
    pub focus: Focus,
    pub mode: Mode,
    pub prompt_input: String,
    pub textarea: TextArea<'static>,
    pub vim_state: Option<Vim>,
    pub current_file: Option<PathBuf>,
    pub dirty: bool,
    pub status_msg: String,
    pub search_query: String,
    pub search_results: Vec<usize>,
    pub move_dirs: Vec<PathBuf>,
    pub move_selected: usize,
}

impl App {
    pub fn new() -> Result<Self> {
        let config = Config::load()?;
        let vault = if let Some(ref path) = config.vault_path {
            if path.exists() {
                Some(Vault::open(path.clone())?)
            } else {
                None
            }
        } else {
            None
        };

        Ok(Self {
            config,
            vault,
            focus: Focus::Sidebar,
            mode: Mode::Normal,
            prompt_input: String::new(),
            textarea: TextArea::default(),
            vim_state: None,
            current_file: None,
            dirty: false,
            status_msg: String::new(),
            search_query: String::new(),
            search_results: Vec::new(),
            move_dirs: Vec::new(),
            move_selected: 0,
        })
    }

    pub fn run(&mut self) -> Result<()> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen)?;
        let backend = CrosstermBackend::new(stdout);
        let mut terminal = Terminal::new(backend)?;

        if self.vault.is_none() {
            self.mode = Mode::Prompt(PromptKind::VaultPath);
            self.status_msg = "Enter vault path:".to_string();
        }

        loop {
            terminal.draw(|f| ui::render(f, self))?;

            if let Some(event) = poll_event()? {
                match event {
                    AppEvent::Key(key) => {
                        let in_editor = self.mode == Mode::Editing;
                        let in_prompt = matches!(self.mode, Mode::Prompt(_) | Mode::Search | Mode::MoveSelect);

                        if in_editor {
                            // Ctrl+S: save without leaving editor
                            if key.code == crossterm::event::KeyCode::Char('s')
                                && key.modifiers == KeyModifiers::CONTROL
                            {
                                self.save_current()?;
                                continue;
                            }

                            if let Some(vim) = self.vim_state.as_mut() {
                                let input = tui_textarea::Input::from(key);
                                let transition = vim.transition(input, &mut self.textarea);
                                match transition {
                                    VimTransition::Mode(mode) => {
                                        self.apply_vim_cursor_style(&mode);
                                        if matches!(mode, VimMode::Insert | VimMode::Visual) {
                                            self.dirty = true;
                                        }
                                    }
                                    VimTransition::Save => {
                                        self.save_current()?;
                                    }
                                    VimTransition::Quit => {
                                        self.save_current()?;
                                        self.mode = Mode::Normal;
                                        self.focus = Focus::Sidebar;
                                        self.vim_state = None;
                                    }
                                    VimTransition::Nop => {}
                                }
                            }
                            continue;
                        }

                        if let Some(action) = key_to_action(key, in_editor, in_prompt) {
                            if self.handle_action(action)? {
                                break;
                            }
                        }
                    }
                    AppEvent::Tick => {}
                }
            }
        }

        disable_raw_mode()?;
        execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
        execute!(io::stdout(), crossterm::cursor::SetCursorStyle::DefaultUserShape)?;
        Ok(())
    }

    fn handle_action(&mut self, action: Action) -> Result<bool> {
        match &self.mode.clone() {
            Mode::Prompt(kind) => {
                match action {
                    Action::Confirm => self.confirm_prompt(kind.clone())?,
                    Action::Cancel => {
                        self.mode = Mode::Normal;
                        self.prompt_input.clear();
                        self.status_msg.clear();
                    }
                    Action::Char(c) => self.prompt_input.push(c),
                    Action::Backspace => { self.prompt_input.pop(); }
                    _ => {}
                }
            }
            Mode::Search => {
                match action {
                    Action::Confirm | Action::Cancel => {
                        self.mode = Mode::Normal;
                        self.search_query.clear();
                        self.search_results.clear();
                    }
                    Action::Char(c) => {
                        self.search_query.push(c);
                        self.do_search();
                    }
                    Action::Backspace => {
                        self.search_query.pop();
                        self.do_search();
                    }
                    Action::MoveDown => {
                        if let Some(vault) = &mut self.vault {
                            if !self.search_results.is_empty() {
                                let pos = self.search_results.iter().position(|&i| i == vault.selected).unwrap_or(0);
                                let next = (pos + 1).min(self.search_results.len() - 1);
                                vault.selected = self.search_results[next];
                            }
                        }
                    }
                    Action::MoveUp => {
                        if let Some(vault) = &mut self.vault {
                            if !self.search_results.is_empty() {
                                let pos = self.search_results.iter().position(|&i| i == vault.selected).unwrap_or(0);
                                let prev = pos.saturating_sub(1);
                                vault.selected = self.search_results[prev];
                            }
                        }
                    }
                    _ => {}
                }
            }
            Mode::MoveSelect => {
                match action {
                    Action::MoveDown => {
                        self.move_selected = (self.move_selected + 1).min(self.move_dirs.len().saturating_sub(1));
                    }
                    Action::MoveUp => {
                        self.move_selected = self.move_selected.saturating_sub(1);
                    }
                    Action::Confirm => self.confirm_move()?,
                    Action::Cancel => {
                        self.mode = Mode::Normal;
                        self.move_dirs.clear();
                    }
                    _ => {}
                }
            }
            Mode::Help => {
                self.mode = Mode::Normal;
            }
            Mode::Normal | Mode::Editing => {
                match action {
                    Action::Quit => return Ok(true),
                    Action::MoveDown => {
                        if let Some(vault) = &mut self.vault {
                            vault.selected = (vault.selected + 1).min(vault.entries.len().saturating_sub(1));
                        }
                    }
                    Action::MoveUp => {
                        if let Some(vault) = &mut self.vault {
                            vault.selected = vault.selected.saturating_sub(1);
                        }
                    }
                    Action::OpenNote => self.open_selected()?,
                    Action::NewNote => {
                        self.mode = Mode::Prompt(PromptKind::NewNote);
                        self.prompt_input.clear();
                        self.status_msg = "New note name:".to_string();
                    }
                    Action::NewFolder => {
                        self.mode = Mode::Prompt(PromptKind::NewFolder);
                        self.prompt_input.clear();
                        self.status_msg = "New folder name:".to_string();
                    }
                    Action::Delete => {
                        self.mode = Mode::Prompt(PromptKind::Delete);
                        self.prompt_input.clear();
                        let name = self.vault.as_ref()
                            .and_then(|v| v.selected_entry())
                            .map(|e| e.name.clone())
                            .unwrap_or_default();
                        self.status_msg = format!("Delete '{}'? (y/n)", name);
                    }
                    Action::Rename => {
                        let name = self.vault.as_ref()
                            .and_then(|v| v.selected_entry())
                            .map(|e| e.name.clone())
                            .unwrap_or_default();
                        self.prompt_input = name;
                        self.mode = Mode::Prompt(PromptKind::Rename);
                        self.status_msg = "Rename to:".to_string();
                    }
                    Action::Move => {
                        if let Some(vault) = &self.vault {
                            self.move_dirs = vault.dirs();
                            self.move_selected = 0;
                            self.mode = Mode::MoveSelect;
                        }
                    }
                    Action::Search => {
                        self.mode = Mode::Search;
                        self.search_query.clear();
                        self.search_results.clear();
                        self.status_msg = "Search:".to_string();
                    }
                    Action::SwitchFocus => {
                        self.focus = match self.focus {
                            Focus::Sidebar => Focus::Editor,
                            Focus::Editor => Focus::Sidebar,
                        };
                    }
                    Action::SwitchVault => {
                        self.mode = Mode::Prompt(PromptKind::VaultPath);
                        self.prompt_input.clear();
                        self.status_msg = "Enter vault path:".to_string();
                    }
                    Action::OpenExternal => self.open_external()?,
                    Action::Help => {
                        self.mode = Mode::Help;
                    }
                    _ => {}
                }
            }
        }
        Ok(false)
    }

    fn open_selected(&mut self) -> Result<()> {
        let entry = self.vault.as_ref().and_then(|v| v.selected_entry()).cloned();
        if let Some(entry) = entry {
            if !entry.is_dir {
                let content = self.vault.as_ref().unwrap().read_note(&entry.path)?;
                let lines: Vec<String> = content.lines().map(|l| l.to_string()).collect();
                self.textarea = TextArea::new(lines);
                self.current_file = Some(entry.path);
                self.mode = Mode::Editing;
                self.focus = Focus::Editor;
                self.dirty = false;
                self.vim_state = Some(Vim::new(VimMode::Normal));
                self.apply_vim_cursor_style(&VimMode::Normal);
            }
        }
        Ok(())
    }

    fn apply_vim_cursor_style(&mut self, mode: &VimMode) {
        use crossterm::{cursor::SetCursorStyle, execute};
        match mode {
            VimMode::Normal | VimMode::Operator(_) | VimMode::Command => {
                self.textarea.set_cursor_style(Style::default().add_modifier(Modifier::REVERSED));
                self.textarea.set_cursor_line_style(Style::default());
                let _ = execute!(io::stdout(), SetCursorStyle::SteadyBlock);
            }
            VimMode::Insert => {
                // Hide the fake block cursor; the real terminal bar cursor is
                // positioned by render_editor via f.set_cursor_position().
                self.textarea.set_cursor_style(Style::default());
                self.textarea.set_cursor_line_style(
                    Style::default().add_modifier(Modifier::UNDERLINED),
                );
                let _ = execute!(io::stdout(), SetCursorStyle::BlinkingBar);
            }
            VimMode::Visual => {
                self.textarea.set_cursor_style(
                    Style::default().bg(Color::Blue).add_modifier(Modifier::REVERSED),
                );
                self.textarea.set_cursor_line_style(Style::default());
                let _ = execute!(io::stdout(), SetCursorStyle::SteadyBlock);
            }
        }
    }

    pub fn vim_mode_label(&self) -> String {
        match self.vim_state.as_ref().map(|v| (v.mode, &v.cmd_buf)) {
            Some((VimMode::Command, buf)) => format!(":{}", buf),
            Some((VimMode::Insert, _)) => "-- INSERT --".into(),
            Some((VimMode::Visual, _)) => "-- VISUAL --".into(),
            Some((VimMode::Operator(_), _)) => "-- OPERATOR --".into(),
            Some((VimMode::Normal, _)) | None => "-- NORMAL --".into(),
        }
    }

    fn save_current(&mut self) -> Result<()> {
        if let (Some(path), true) = (&self.current_file.clone(), self.dirty) {
            let content = self.textarea.lines().join("\n");
            self.vault.as_ref().unwrap().write_note(path, &content)?;
            self.dirty = false;
            self.status_msg = "Saved.".to_string();
        }
        Ok(())
    }

    fn open_external(&mut self) -> Result<()> {
        if let Some(path) = &self.current_file.clone() {
            let editor = std::env::var("EDITOR").unwrap_or_else(|_| "vim".to_string());
            Command::new(&editor).arg(path).status()?;
            // reload after external edit
            let content = self.vault.as_ref().unwrap().read_note(path)?;
            let lines: Vec<String> = content.lines().map(|l| l.to_string()).collect();
            self.textarea = TextArea::new(lines);
        }
        Ok(())
    }

    fn confirm_prompt(&mut self, kind: PromptKind) -> Result<()> {
        match kind {
            PromptKind::VaultPath => {
                let path = PathBuf::from(shellexpand::tilde(&self.prompt_input).as_ref());
                if !path.exists() {
                    std::fs::create_dir_all(&path)?;
                }
                self.config.vault_path = Some(path.clone());
                self.config.save()?;
                self.vault = Some(Vault::open(path)?);
                self.mode = Mode::Normal;
                self.prompt_input.clear();
                self.status_msg = "Vault opened.".to_string();
            }
            PromptKind::NewNote => {
                if let Some(vault) = &self.vault {
                    let parent = vault.selected_entry()
                        .map(|e| if e.is_dir { e.path.clone() } else { e.path.parent().unwrap().to_path_buf() })
                        .unwrap_or_else(|| vault.root.clone());
                    vault.create_note(&parent, &self.prompt_input)?;
                }
                self.vault.as_mut().map(|v| v.refresh());
                self.mode = Mode::Normal;
                self.prompt_input.clear();
            }
            PromptKind::NewFolder => {
                if let Some(vault) = &self.vault {
                    let parent = vault.selected_entry()
                        .map(|e| if e.is_dir { e.path.clone() } else { e.path.parent().unwrap().to_path_buf() })
                        .unwrap_or_else(|| vault.root.clone());
                    vault.create_folder(&parent, &self.prompt_input)?;
                }
                self.vault.as_mut().map(|v| v.refresh());
                self.mode = Mode::Normal;
                self.prompt_input.clear();
            }
            PromptKind::Delete => {
                if self.prompt_input.to_lowercase() == "y" {
                    if let Some(vault) = &self.vault {
                        if let Some(entry) = vault.selected_entry().cloned() {
                            vault.delete(&entry.path)?;
                        }
                    }
                    self.vault.as_mut().map(|v| v.refresh());
                }
                self.mode = Mode::Normal;
                self.prompt_input.clear();
            }
            PromptKind::Rename => {
                if let Some(vault) = &self.vault {
                    if let Some(entry) = vault.selected_entry().cloned() {
                        vault.rename(&entry.path, &self.prompt_input)?;
                    }
                }
                self.vault.as_mut().map(|v| v.refresh());
                self.mode = Mode::Normal;
                self.prompt_input.clear();
            }
        }
        Ok(())
    }

    fn confirm_move(&mut self) -> Result<()> {
        let dest = self.move_dirs.get(self.move_selected).cloned();
        if let (Some(vault), Some(dest)) = (&self.vault, dest) {
            if let Some(entry) = vault.selected_entry().cloned() {
                vault.move_to(&entry.path, &dest)?;
            }
        }
        self.vault.as_mut().map(|v| v.refresh());
        self.mode = Mode::Normal;
        self.move_dirs.clear();
        Ok(())
    }

    fn do_search(&mut self) {
        if let Some(vault) = &self.vault {
            self.search_results = vault.search(&self.search_query);
            if let Some(&first) = self.search_results.first() {
                vault.entries.get(first); // just verify exists
            }
        }
    }
}
