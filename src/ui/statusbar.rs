use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    widgets::Paragraph,
};

use crate::app::{App, Mode};

pub fn render_statusbar(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(25), Constraint::Min(1)])
        .split(area);

    // Left: vim mode badge or prompt
    let (left_text, left_style) = match &app.mode {
        Mode::Editing => (
            app.vim_mode_label().to_string(),
            Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
        ),
        Mode::Prompt(_) | Mode::Search => (
            format!("{} {}", app.status_msg, app.prompt_input),
            Style::default().fg(Color::Yellow),
        ),
        _ => (app.status_msg.clone(), Style::default().fg(Color::DarkGray)),
    };

    f.render_widget(Paragraph::new(left_text).style(left_style), chunks[0]);

    // Right: contextual hints
    let hints = match &app.mode {
        Mode::Normal => " n:new  N:folder  d:del  r:rename  m:move  /:search  v:vault  ?:help  q:quit",
        Mode::Editing => " i/a:insert  v:visual  :wq/ZZ:save+quit  Ctrl+S:save",
        Mode::Search => " Enter/Esc:close  j/k:navigate",
        Mode::MoveSelect => " Enter:confirm  Esc:cancel  j/k:navigate",
        Mode::Prompt(_) => " Enter:confirm  Esc:cancel",
        Mode::Help => " any key:close",
    };

    f.render_widget(
        Paragraph::new(hints)
            .style(Style::default().fg(Color::DarkGray).add_modifier(Modifier::DIM)),
        chunks[1],
    );
}
