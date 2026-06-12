use ratatui::layout::{Constraint, Direction, Layout, Rect};

pub struct Areas {
    /// Sidebar top: collections + requests tree.
    pub collections: Rect,
    /// Sidebar bottom: collection config summary (collapsed).
    pub coll_config_summary: Rect,
    /// Main content area (request line + tabs + response, OR collection config editor).
    pub content: Rect,
    /// Footer key-hint bar.
    pub footer: Rect,
}

const SIDEBAR_WIDTH: u16 = 26;
const FOOTER_HEIGHT: u16 = 3;
/// Height of collapsed sidebar-bottom panel.
const COLLAPSED_PANEL: u16 = 4;

pub fn main(area: Rect) -> Areas {
    let [body, footer] = Layout::vertical([
        Constraint::Min(0),
        Constraint::Length(FOOTER_HEIGHT),
    ])
    .areas(area);

    let [sidebar, content] = Layout::horizontal([
        Constraint::Length(SIDEBAR_WIDTH),
        Constraint::Min(0),
    ])
    .areas(body);

    let [collections, coll_config_summary] = Layout::vertical([
        Constraint::Min(0),
        Constraint::Length(COLLAPSED_PANEL),
    ])
    .areas(sidebar);

    Areas {
        collections,
        coll_config_summary,
        content,
        footer,
    }
}

/// Split the content area into request_line / tabs / response.
pub struct ContentAreas {
    pub request_line: Rect,
    pub tabs: Rect,
    pub response: Rect,
}

pub fn content(area: Rect) -> ContentAreas {
    let [request_line, tabs, response] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Ratio(1, 3),
        Constraint::Min(0),
    ])
    .areas(area);

    ContentAreas {
        request_line,
        tabs,
        response,
    }
}
