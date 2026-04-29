use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
};

use crate::app::{App, Focus, Mode};
use crate::vim::VimMode;

pub fn render_editor(f: &mut Frame, app: &mut App, area: Rect) {
    let focused = app.focus == Focus::Editor || app.mode == Mode::Editing;

    let border_style = if focused {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let title = app
        .current_file
        .as_ref()
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "No file".to_string());

    let dirty_marker = if app.dirty { " [+]" } else { "" };

    let block = Block::default()
        .title(format!(" {}{} ", title, dirty_marker))
        .borders(Borders::ALL)
        .border_style(border_style);

    if app.mode == Mode::Editing {
        app.textarea.set_block(block);
        f.render_widget(&app.textarea, area);

        // In insert mode, position the real terminal cursor so the
        // OS renders a bar cursor instead of tui-textarea's fake block.
        if matches!(app.vim_state.as_ref().map(|v| v.mode), Some(VimMode::Insert)) {
            let (row, col) = app.textarea.cursor();
            // +1 to skip the border on each side
            let x = area.x + 1 + col as u16;
            let y = area.y + 1 + row as u16;
            f.set_cursor_position((x, y));
        }
    } else {
        let content = app.textarea.lines().join("\n");
        let para = Paragraph::new(content).block(block);
        f.render_widget(para, area);
    }
}
