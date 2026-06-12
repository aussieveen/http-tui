use crossterm::event::{Event as CrosstermEvent, KeyEventKind};
use ratatui::{DefaultTerminal, Frame};

use crate::{
    events::{
        event::{AppEvent, Event},
        handler::EventHandler,
        sender::EventSender,
        task,
    },
    input::{
        key_bindings::register_bindings,
        key_context::KeyContext,
        key_event_map::KeyEventMap,
    },
    persistence::Persister,
    state::{
        app::{AppFocus, AppState, CollectionConfigEdit, EditingRequest, ResponseState, TreeItem},
        request::{Collection, Header, SavedRequest},
    },
    ui::{
        layout,
        widgets::{coll_config, collections, footer, request_line, response, tabs},
    },
};

pub struct App {
    running: bool,
    pub(crate) state: AppState,
    event_handler: EventHandler,
    event_sender: EventSender,
    key_event_map: KeyEventMap,
    persister: Persister,
}

impl App {
    pub fn new(persister: Persister) -> Self {
        let event_handler = EventHandler::new();
        let event_sender = event_handler.sender();
        Self {
            running: true,
            state: AppState::new(),
            event_handler,
            event_sender,
            key_event_map: KeyEventMap::default(),
            persister,
        }
    }

    pub async fn run(mut self, mut terminal: DefaultTerminal) -> color_eyre::Result<()> {
        register_bindings(&mut self.key_event_map);

        match self.persister.load() {
            Ok(cols) => self.state.set_collections(cols),
            Err(e) => self.state.error = Some(e.to_string()),
        }

        while self.running {
            terminal.draw(|frame| self.render(frame))?;

            match self.event_handler.next().await? {
                Event::Tick => {}
                Event::Crossterm(CrosstermEvent::Key(key))
                    if key.kind == KeyEventKind::Press =>
                {
                    self.handle_key(key);
                }
                Event::Crossterm(_) => {}
                Event::App(event) => self.handle_app_event(event),
            }
        }

        Ok(())
    }

    fn render(&mut self, frame: &mut Frame) {
        let areas = layout::main(frame.area());

        collections::render(frame, areas.collections, &self.state);
        coll_config::render_summary(frame, areas.coll_config_summary, &self.state);

        if self.state.focus == AppFocus::CollectionConfig {
            if let Some(edit) = &self.state.config_edit {
                coll_config::render_editor(frame, areas.content, edit);
            }
        } else {
            let ca = layout::content(areas.content);
            request_line::render(frame, ca.request_line, &self.state);
            tabs::render(frame, ca.tabs, &self.state);
            response::render(frame, ca.response, &self.state);
        }

        footer::render(frame, areas.footer, &self.state);
    }

    fn handle_key(&mut self, key: crossterm::event::KeyEvent) {
        for context in self.context_stack() {
            if let Some(event) = self.key_event_map.resolve(context, key) {
                self.event_sender.send(event);
                return;
            }
        }
    }

    fn context_stack(&self) -> Vec<KeyContext> {
        let mut stack = Vec::new();
        match self.state.focus {
            AppFocus::List => stack.push(KeyContext::List),
            AppFocus::CollectionConfig => stack.push(KeyContext::CollectionConfig),
            AppFocus::RequestLine => stack.push(KeyContext::RequestLine),
            AppFocus::TabsArea => stack.push(KeyContext::TabsArea),
            AppFocus::Response => stack.push(KeyContext::Response),
        }
        if self.state.error.is_some() {
            stack.clear();
            stack.push(KeyContext::ErrorPopup);
        }
        stack.push(KeyContext::Global);
        stack
    }

    fn focus_order() -> &'static [AppFocus] {
        &[
            AppFocus::List,
            AppFocus::RequestLine,
            AppFocus::TabsArea,
            AppFocus::Response,
        ]
    }

    fn next_focus(&mut self) {
        let order = Self::focus_order();
        let cur = order
            .iter()
            .position(|f| *f == self.state.focus)
            .unwrap_or(0);
        self.state.focus = order[(cur + 1) % order.len()];
    }

    fn prev_focus(&mut self) {
        let order = Self::focus_order();
        let cur = order
            .iter()
            .position(|f| *f == self.state.focus)
            .unwrap_or(0);
        self.state.focus = order[(cur + order.len() - 1) % order.len()];
    }

    fn handle_app_event(&mut self, event: AppEvent) {
        match event {
            AppEvent::Quit => self.running = false,

            AppEvent::NextPane => self.next_focus(),
            AppEvent::PrevPane => self.prev_focus(),

            AppEvent::DismissError => self.state.error = None,

            // --- List navigation ---
            AppEvent::MoveUp => self.state.move_up(),
            AppEvent::MoveDown => self.state.move_down(),
            AppEvent::ToggleExpand => self.state.toggle_expand(),
            AppEvent::LoadRequest => self.state.load_selected_request(),

            AppEvent::NewCollection => {
                let col = Collection::new("New Collection");
                self.state.collections.push(col);
                self.state.expanded.push(false);
                let ci = self.state.collections.len() - 1;
                self.state.selected = Some(TreeItem::Collection(ci));
                self.open_collection_config(ci);
            }

            AppEvent::NewRequest => {
                if let Some(ci) = self.state.selected_collection_index() {
                    let req = SavedRequest::new("New Request");
                    self.state.collections[ci].requests.push(req);
                    self.state.expanded[ci] = true;
                    let ri = self.state.collections[ci].requests.len() - 1;
                    self.state.selected = Some(TreeItem::Request { collection: ci, request: ri });
                    self.state.editing = Some(EditingRequest::blank(ci));
                    // Set the request index so saving replaces the right slot
                    if let Some(e) = &mut self.state.editing {
                        e.request_index = Some(ri);
                    }
                    self.state.focus = AppFocus::RequestLine;
                    let _ = self.persister.save(&self.state.collections);
                }
            }

            AppEvent::DeleteSelected => {
                match self.state.selected {
                    Some(TreeItem::Collection(ci)) => {
                        self.state.collections.remove(ci);
                        self.state.expanded.remove(ci);
                        self.state.selected = None;
                        self.state.editing = None;
                        let _ = self.persister.save(&self.state.collections);
                    }
                    Some(TreeItem::Request { collection: ci, request: ri }) => {
                        self.state.collections[ci].requests.remove(ri);
                        self.state.selected = Some(TreeItem::Collection(ci));
                        self.state.editing = None;
                        let _ = self.persister.save(&self.state.collections);
                    }
                    None => {}
                }
            }

            // --- Collection Config ---
            AppEvent::OpenCollectionConfig => {
                if let Some(ci) = self.state.selected_collection_index() {
                    self.open_collection_config(ci);
                }
            }

            AppEvent::NextConfigField => {
                if let Some(edit) = &mut self.state.config_edit {
                    edit.next_field();
                }
            }

            AppEvent::SaveCollectionConfig => {
                if let Some(edit) = self.state.config_edit.take() {
                    let ci = edit.collection_index;
                    if let Some(col) = self.state.collections.get_mut(ci) {
                        col.name = edit.name;
                        col.base_url = edit.base_url;
                    }
                    let _ = self.persister.save(&self.state.collections);
                }
                self.state.focus = AppFocus::List;
            }

            AppEvent::CancelCollectionConfig => {
                self.state.config_edit = None;
                self.state.focus = AppFocus::List;
            }

            // --- Text input (shared across editing contexts) ---
            AppEvent::AddChar(c) => self.add_char(c),
            AppEvent::RemoveChar => self.remove_char(),

            // --- Request editing ---
            AppEvent::CycleMethod => {
                if let Some(e) = &mut self.state.editing {
                    e.method = e.method.next();
                }
            }

            AppEvent::NextTab => {
                self.state.active_tab = self.state.active_tab.next();
            }
            AppEvent::PrevTab => {
                self.state.active_tab = self.state.active_tab.prev();
            }

            AppEvent::SendRequest => {
                if let Some(edit) = &self.state.editing {
                    let ci = edit.collection_index;
                    let base = self
                        .state
                        .collections
                        .get(ci)
                        .map(|c| c.base_url.clone())
                        .unwrap_or_default();
                    let url = format!("{}{}", base.trim_end_matches('/'), edit.path.clone());
                    let method = edit.method.to_string();
                    let body = if edit.body.is_empty() {
                        None
                    } else {
                        Some(edit.body.clone())
                    };
                    self.state.sending = true;
                    self.state.response = None;
                    task::spawn_send(url, method, body, self.event_sender.clone());
                }
            }

            AppEvent::SaveRequest => {
                if let Some(edit) = &self.state.editing {
                    let ci = edit.collection_index;
                    if let Some(ri) = edit.request_index {
                        if let Some(req) = self
                            .state
                            .collections
                            .get_mut(ci)
                            .and_then(|c| c.requests.get_mut(ri))
                        {
                            req.method = edit.method;
                            req.path = edit.path.clone();
                            req.body = if edit.body.is_empty() {
                                None
                            } else {
                                Some(edit.body.clone())
                            };
                        }
                        let _ = self.persister.save(&self.state.collections);
                    }
                }
            }

            // --- Response ---
            AppEvent::ScrollUp => {
                if let Some(r) = &mut self.state.response {
                    r.scroll = r.scroll.saturating_sub(1);
                }
            }
            AppEvent::ScrollDown => {
                if let Some(r) = &mut self.state.response {
                    r.scroll += 1;
                }
            }

            AppEvent::ResponseReceived { status, body, elapsed_ms } => {
                self.state.sending = false;
                self.state.response = Some(ResponseState::new(status, body, elapsed_ms));
                self.state.focus = AppFocus::Response;
            }

            AppEvent::HttpError(msg) => {
                self.state.sending = false;
                self.state.error = Some(msg);
            }
        }
    }

    fn open_collection_config(&mut self, ci: usize) {
        if let Some(col) = self.state.collections.get(ci) {
            self.state.config_edit = Some(CollectionConfigEdit::from_collection(ci, col));
            self.state.focus = AppFocus::CollectionConfig;
        }
    }

    fn add_char(&mut self, c: char) {
        match self.state.focus {
            AppFocus::CollectionConfig => {
                if let Some(edit) = &mut self.state.config_edit {
                    edit.active_field_mut().push(c);
                }
            }
            AppFocus::RequestLine => {
                if let Some(e) = &mut self.state.editing {
                    e.path.push(c);
                }
            }
            AppFocus::TabsArea => {
                use crate::state::app::ActiveTab;
                if let Some(e) = &mut self.state.editing {
                    match self.state.active_tab {
                        ActiveTab::Headers => e.headers_raw.push(c),
                        ActiveTab::Body => e.body.push(c),
                        ActiveTab::Params => e.params_raw.push(c),
                    }
                }
            }
            _ => {}
        }
    }

    fn remove_char(&mut self) {
        match self.state.focus {
            AppFocus::CollectionConfig => {
                if let Some(edit) = &mut self.state.config_edit {
                    edit.active_field_mut().pop();
                }
            }
            AppFocus::RequestLine => {
                if let Some(e) = &mut self.state.editing {
                    e.path.pop();
                }
            }
            AppFocus::TabsArea => {
                use crate::state::app::ActiveTab;
                if let Some(e) = &mut self.state.editing {
                    match self.state.active_tab {
                        ActiveTab::Headers => { e.headers_raw.pop(); }
                        ActiveTab::Body => { e.body.pop(); }
                        ActiveTab::Params => { e.params_raw.pop(); }
                    }
                }
            }
            _ => {}
        }
    }
}
