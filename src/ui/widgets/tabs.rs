use ratatui::{
    Frame,
    layout::Rect,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use crate::{
    state::app::{ActiveTab, AppFocus, AppState},
    ui::styles,
};

pub fn render(frame: &mut Frame, area: Rect, state: &AppState) {
    let focused = state.focus == AppFocus::TabsArea;
    let border_style = if focused {
        styles::focused_border()
    } else {
        styles::normal_border()
    };

    let tab_line = Line::from(vec![
        tab_span(ActiveTab::Headers, state.active_tab),
        Span::raw("  "),
        tab_span(ActiveTab::Body, state.active_tab),
        Span::raw("  "),
        tab_span(ActiveTab::Params, state.active_tab),
    ]);

    let content = match &state.editing {
        None => String::new(),
        Some(e) => match state.active_tab {
            ActiveTab::Headers => e.headers_raw.clone(),
            ActiveTab::Body => e.body.clone(),
            ActiveTab::Params => e.params_raw.clone(),
        },
    };

    let title = format!(" {} ", state.active_tab.label());
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(border_style)
        .title(tab_line);

    frame.render_widget(Paragraph::new(content).block(block), area);
}

fn tab_span(tab: ActiveTab, active: ActiveTab) -> Span<'static> {
    let label = tab.label();
    if tab == active {
        Span::styled(label, styles::active_tab())
    } else {
        Span::styled(label, styles::inactive_tab())
    }
}
