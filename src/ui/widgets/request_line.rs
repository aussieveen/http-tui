use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use crate::{
    state::app::{AppFocus, AppState},
    ui::styles,
};

pub fn render(frame: &mut Frame, area: Rect, state: &AppState) {
    let focused = state.focus == AppFocus::RequestLine;
    let border_style = if focused {
        styles::focused_border()
    } else {
        styles::normal_border()
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(border_style)
        .title(" Request ");

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let [method_area, path_area] = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(8), Constraint::Min(0)])
        .areas(inner);

    let (method_str, path_str) = match &state.editing {
        Some(e) => (e.method.to_string(), e.path.clone()),
        None => ("GET".to_string(), String::new()),
    };

    let method_widget = Paragraph::new(Line::from(Span::styled(
        format!(" {method_str} "),
        styles::method_style(&method_str),
    )));

    let path_widget = Paragraph::new(path_str);

    frame.render_widget(method_widget, method_area);
    frame.render_widget(path_widget, path_area);
}
