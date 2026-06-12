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
    let focused = state.focus == AppFocus::Response;
    let border_style = if focused {
        styles::focused_border()
    } else {
        styles::normal_border()
    };

    let (title, body) = match &state.response {
        None => {
            if state.sending {
                (" Response — Sending… ".to_string(), String::new())
            } else {
                (" Response ".to_string(), String::new())
            }
        }
        Some(r) => {
            let title = format!(
                " Response — {} {} • {}ms ",
                r.status,
                status_text(r.status),
                r.elapsed_ms
            );
            (title, r.body.clone())
        }
    };

    let title_style = match &state.response {
        Some(r) => styles::status_style(r.status),
        None => styles::normal_border(),
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(border_style)
        .title(Span::styled(title, title_style));

    let scroll = state
        .response
        .as_ref()
        .map(|r| r.scroll)
        .unwrap_or(0);

    frame.render_widget(
        Paragraph::new(body).block(block).scroll((scroll, 0)),
        area,
    );
}

fn status_text(status: u16) -> &'static str {
    match status {
        200 => "OK",
        201 => "Created",
        204 => "No Content",
        301 => "Moved Permanently",
        302 => "Found",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        500 => "Internal Server Error",
        502 => "Bad Gateway",
        503 => "Service Unavailable",
        _ => "",
    }
}
