use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout},
};

use crate::app::{App, Focus, Mode};

mod editor;
mod sidebar;
mod statusbar;

pub use editor::render_editor;
pub use sidebar::render_sidebar;
pub use statusbar::render_statusbar;

pub fn render(f: &mut Frame, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(2)])
        .split(f.area());

    let main_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(30), Constraint::Percentage(70)])
        .split(chunks[0]);

    render_sidebar(f, app, main_chunks[0]);
    render_editor(f, app, main_chunks[1]);
    render_statusbar(f, app, chunks[1]);

    if app.mode == Mode::Help {
        render_help(f, app);
    }

    if let Mode::MoveSelect = &app.mode {
        render_move_picker(f, app);
    }
}

fn render_help(f: &mut Frame, _app: &App) {
    use ratatui::{
        layout::Rect,
        style::{Color, Style},
        widgets::{Block, Borders, Clear, Paragraph},
    };
    let help_text = vec![
        " n       New note",
        " N       New folder",
        " d       Delete selected",
        " r       Rename selected",
        " m       Move selected",
        " e       Open in $EDITOR",
        " /       Search notes",
        " v       Switch vault",
        " Tab     Toggle sidebar/editor focus",
        " j/k     Navigate",
        " h/l     Collapse/expand folder",
        " Enter   Open note",
        " Esc     Back / cancel",
        " q       Quit",
        "",
        " Press any key to close",
    ];
    let text = help_text.join("\n");
    let area = centered_rect(50, 60, f.area());
    f.render_widget(Clear, area);
    let block = Paragraph::new(text)
        .block(Block::default().title(" Help ").borders(Borders::ALL))
        .style(Style::default().fg(Color::White));
    f.render_widget(block, area);
}

fn render_move_picker(f: &mut Frame, app: &App) {
    use ratatui::{
        layout::Rect,
        style::{Color, Modifier, Style},
        widgets::{Block, Borders, Clear, List, ListItem, ListState},
    };
    let items: Vec<ListItem> = app
        .move_dirs
        .iter()
        .map(|p| {
            let display = p.to_string_lossy();
            ListItem::new(display.to_string())
        })
        .collect();

    let mut state = ListState::default();
    state.select(Some(app.move_selected));

    let area = centered_rect(60, 50, f.area());
    f.render_widget(Clear, area);
    let list = List::new(items)
        .block(Block::default().title(" Move to ").borders(Borders::ALL))
        .highlight_style(Style::default().fg(Color::Black).bg(Color::White).add_modifier(Modifier::BOLD));
    f.render_stateful_widget(list, area, &mut state);
}

fn centered_rect(percent_x: u16, percent_y: u16, r: ratatui::layout::Rect) -> ratatui::layout::Rect {
    use ratatui::layout::{Constraint, Direction, Layout};
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
