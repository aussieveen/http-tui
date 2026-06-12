use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState},
};

use crate::{
    state::app::{AppFocus, AppState, TreeItem},
    ui::styles,
};

pub fn render(frame: &mut Frame, area: Rect, state: &AppState) {
    let focused = state.focus == AppFocus::List;
    let border_style = if focused {
        styles::focused_border()
    } else {
        styles::normal_border()
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(border_style)
        .title(" Collections ");

    let tree = state.visible_tree();
    let items: Vec<ListItem> = tree
        .iter()
        .map(|item| match item {
            TreeItem::Collection(ci) => {
                let col = &state.collections[*ci];
                let expanded = state.expanded.get(*ci).copied().unwrap_or(false);
                let icon = if expanded { "▼" } else { "▶" };
                let line = Line::from(vec![
                    Span::styled(format!("{icon} "), Style::default().fg(Color::Yellow)),
                    Span::raw(col.name.clone()),
                ]);
                ListItem::new(line)
            }
            TreeItem::Request { collection: ci, request: ri } => {
                let req = &state.collections[*ci].requests[*ri];
                let method = req.method.to_string();
                let line = Line::from(vec![
                    Span::raw("  "),
                    Span::styled(
                        format!("{method:<6}"),
                        styles::method_style(&method),
                    ),
                    Span::raw(req.path.clone()),
                ]);
                ListItem::new(line)
            }
        })
        .collect();

    let selected_pos = state
        .selected
        .and_then(|sel| tree.iter().position(|i| *i == sel));

    let mut list_state = ListState::default();
    list_state.select(selected_pos);

    let list = List::new(items)
        .block(block)
        .highlight_style(styles::selected_item());

    frame.render_stateful_widget(list, area, &mut list_state);
}
