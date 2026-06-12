use ratatui::{
    Frame,
    layout::Rect,
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use crate::{
    state::app::{AppFocus, AppState, CollectionConfigEdit, TreeItem},
    ui::styles,
};

/// Collapsed summary panel in the sidebar bottom.
pub fn render_summary(frame: &mut Frame, area: Rect, state: &AppState) {
    let border_style = styles::normal_border();
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(border_style)
        .title(" Collection Config ");

    let text = match state.selected_collection_index() {
        Some(ci) => {
            let col = &state.collections[ci];
            let url = if col.base_url.is_empty() {
                "(no base URL)".to_string()
            } else {
                truncate(&col.base_url, (area.width.saturating_sub(4)) as usize)
            };
            vec![
                Line::from(Span::raw(col.name.clone())),
                Line::from(Span::styled(url, styles::key_hint())),
            ]
        }
        None => vec![Line::from(Span::styled("(none selected)", styles::key_hint()))],
    };

    frame.render_widget(Paragraph::new(text).block(block), area);
}

/// Full config editor rendered in the main content area.
pub fn render_editor(frame: &mut Frame, area: Rect, edit: &CollectionConfigEdit) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(styles::focused_border())
        .title(" Collection Config ");

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let field_style = |idx: usize| {
        if idx == edit.active_field {
            styles::focused_border()
        } else {
            styles::normal_border()
        }
    };

    use ratatui::layout::{Constraint, Layout};
    let [name_area, url_area, hint_area] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Length(3),
        Constraint::Length(1),
    ])
    .areas(inner);

    // Name field
    let name_block = Block::default()
        .borders(Borders::ALL)
        .border_style(field_style(0))
        .title(" Label ");
    frame.render_widget(
        Paragraph::new(edit.name.clone()).block(name_block),
        name_area,
    );

    // Base URL field
    let url_block = Block::default()
        .borders(Borders::ALL)
        .border_style(field_style(1))
        .title(" Base URL ");
    frame.render_widget(
        Paragraph::new(edit.base_url.clone()).block(url_block),
        url_area,
    );

    // Hints
    let hints = Line::from(vec![
        Span::styled("[Tab]", styles::key_label()),
        Span::styled(" next field  ", styles::key_hint()),
        Span::styled("[Enter]", styles::key_label()),
        Span::styled(" save  ", styles::key_hint()),
        Span::styled("[Esc]", styles::key_label()),
        Span::styled(" cancel", styles::key_hint()),
    ]);
    frame.render_widget(Paragraph::new(hints), hint_area);
}

fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        format!("{}…", &s[..max.saturating_sub(1)])
    }
}
