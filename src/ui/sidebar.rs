use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, List, ListItem, ListState},
};

use crate::app::{App, Focus, Mode};

pub fn render_sidebar(f: &mut Frame, app: &App, area: Rect) {
    let focused = app.focus == Focus::Sidebar && app.mode != Mode::Editing;

    let border_style = if focused {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let title = app
        .vault
        .as_ref()
        .map(|v| {
            v.root
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "vault".to_string())
        })
        .unwrap_or_else(|| "No vault".to_string());

    let entries = app.vault.as_ref().map(|v| &v.entries);
    let selected = app.vault.as_ref().map(|v| v.selected).unwrap_or(0);

    let search_active = matches!(app.mode, Mode::Search);

    let items: Vec<ListItem> = entries
        .map(|entries| {
            entries
                .iter()
                .enumerate()
                .map(|(i, e)| {
                    let indent = "  ".repeat(e.depth.saturating_sub(1));
                    let icon = if e.is_dir { "▶ " } else { "  " };
                    let text = format!("{}{}{}", indent, icon, e.name);

                    let highlighted = search_active && app.search_results.contains(&i);
                    let style = if highlighted {
                        Style::default().fg(Color::Green)
                    } else {
                        Style::default()
                    };

                    ListItem::new(text).style(style)
                })
                .collect()
        })
        .unwrap_or_default();

    let mut state = ListState::default();
    state.select(Some(selected));

    let list = List::new(items)
        .block(
            Block::default()
                .title(format!(" {} ", title))
                .borders(Borders::ALL)
                .border_style(border_style),
        )
        .highlight_style(
            Style::default()
                .fg(Color::Black)
                .bg(Color::White)
                .add_modifier(Modifier::BOLD),
        );

    f.render_stateful_widget(list, area, &mut state);
}
