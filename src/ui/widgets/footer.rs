use ratatui::{
    Frame,
    layout::Rect,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use crate::{
    state::app::{AppFocus, AppState},
    ui::styles,
};

pub fn render(frame: &mut Frame, area: Rect, state: &AppState) {
    let block = Block::default().borders(Borders::ALL).border_style(styles::normal_border());

    let hints: Line = match state.focus {
        AppFocus::List => Line::from(vec![
            key("[↑↓]"), hint(" nav  "),
            key("[Enter]"), hint(" expand  "),
            key("[l/→]"), hint(" load  "),
            key("[n]"), hint(" new req  "),
            key("[c]"), hint(" new collection  "),
            key("[e]"), hint(" edit collection  "),
            key("[d]"), hint(" delete  "),
            key("[q]"), hint(" quit"),
        ]),
        AppFocus::CollectionConfig => Line::from(vec![
            key("[Tab]"), hint(" next field  "),
            key("[Enter]"), hint(" save  "),
            key("[Esc]"), hint(" cancel"),
        ]),
        AppFocus::RequestLine => Line::from(vec![
            key("[m]"), hint(" cycle method  "),
            key("[s]"), hint(" send  "),
            key("[S]"), hint(" save  "),
            key("[Tab]"), hint(" next pane"),
        ]),
        AppFocus::TabsArea => Line::from(vec![
            key("[[ ]]"), hint(" cycle tab  "),
            key("[Tab]"), hint(" next pane"),
        ]),
        AppFocus::Response => Line::from(vec![
            key("[↑↓]"), hint(" scroll  "),
            key("[Tab]"), hint(" next pane"),
        ]),
    };

    frame.render_widget(Paragraph::new(hints).block(block), area);
}

fn key(s: &'static str) -> Span<'static> {
    Span::styled(s, styles::key_label())
}

fn hint(s: &'static str) -> Span<'static> {
    Span::styled(s, styles::key_hint())
}
