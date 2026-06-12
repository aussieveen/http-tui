use super::request::{Collection, HttpMethod, SavedRequest};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppFocus {
    List,
    CollectionConfig,
    RequestLine,
    TabsArea,
    Response,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    Headers,
    Body,
    Params,
}

impl ActiveTab {
    pub fn next(self) -> Self {
        match self {
            Self::Headers => Self::Body,
            Self::Body => Self::Params,
            Self::Params => Self::Headers,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Self::Headers => Self::Params,
            Self::Body => Self::Headers,
            Self::Params => Self::Body,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Headers => "Headers",
            Self::Body => "Body",
            Self::Params => "Params",
        }
    }
}

/// Identifies a position in the sidebar tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeItem {
    Collection(usize),
    Request { collection: usize, request: usize },
}

/// Editing state for a loaded request.
#[derive(Debug, Clone)]
pub struct EditingRequest {
    pub collection_index: usize,
    pub request_index: Option<usize>, // None = unsaved new request
    pub method: HttpMethod,
    pub path: String,
    pub headers_raw: String,
    pub body: String,
    pub params_raw: String,
}

impl EditingRequest {
    pub fn blank(collection_index: usize) -> Self {
        Self {
            collection_index,
            request_index: None,
            method: HttpMethod::GET,
            path: String::new(),
            headers_raw: String::new(),
            body: String::new(),
            params_raw: String::new(),
        }
    }

    pub fn from_saved(collection_index: usize, request_index: usize, req: &SavedRequest) -> Self {
        Self {
            collection_index,
            request_index: Some(request_index),
            method: req.method,
            path: req.path.clone(),
            headers_raw: req
                .headers
                .iter()
                .map(|h| format!("{}: {}", h.key, h.value))
                .collect::<Vec<_>>()
                .join("\n"),
            body: req.body.clone().unwrap_or_default(),
            params_raw: req
                .params
                .iter()
                .map(|p| format!("{}: {}", p.key, p.value))
                .collect::<Vec<_>>()
                .join("\n"),
        }
    }
}

/// Editing state for collection config (name + base_url).
#[derive(Debug, Clone)]
pub struct CollectionConfigEdit {
    pub collection_index: usize,
    pub name: String,
    pub base_url: String,
    /// Which field is active: 0 = name, 1 = base_url.
    pub active_field: usize,
}

impl CollectionConfigEdit {
    pub fn from_collection(index: usize, col: &Collection) -> Self {
        Self {
            collection_index: index,
            name: col.name.clone(),
            base_url: col.base_url.clone(),
            active_field: 0,
        }
    }

    pub fn active_field_mut(&mut self) -> &mut String {
        if self.active_field == 0 {
            &mut self.name
        } else {
            &mut self.base_url
        }
    }

    pub fn next_field(&mut self) {
        self.active_field = (self.active_field + 1) % 2;
    }
}

/// Received HTTP response.
#[derive(Debug, Clone)]
pub struct ResponseState {
    pub status: u16,
    pub body: String,
    pub elapsed_ms: u64,
    pub scroll: u16,
}

impl ResponseState {
    pub fn new(status: u16, body: String, elapsed_ms: u64) -> Self {
        Self {
            status,
            body,
            elapsed_ms,
            scroll: 0,
        }
    }
}

pub struct AppState {
    pub collections: Vec<Collection>,
    pub focus: AppFocus,
    /// Which tree item is highlighted in the sidebar.
    pub selected: Option<TreeItem>,
    /// Whether each collection is expanded in the tree.
    pub expanded: Vec<bool>,
    /// The request currently loaded into the editor.
    pub editing: Option<EditingRequest>,
    /// Collection config being edited (when focus == CollectionConfig).
    pub config_edit: Option<CollectionConfigEdit>,
    pub active_tab: ActiveTab,
    pub response: Option<ResponseState>,
    pub error: Option<String>,
    pub sending: bool,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            collections: Vec::new(),
            focus: AppFocus::List,
            selected: None,
            expanded: Vec::new(),
            editing: None,
            config_edit: None,
            active_tab: ActiveTab::Headers,
            response: None,
            error: None,
            sending: false,
        }
    }

    /// Load collections; rebuild expanded flags.
    pub fn set_collections(&mut self, collections: Vec<Collection>) {
        self.expanded = vec![false; collections.len()];
        self.collections = collections;
    }

    /// Flat list of tree items in display order (only expanded collections show children).
    pub fn visible_tree(&self) -> Vec<TreeItem> {
        let mut items = Vec::new();
        for (ci, col) in self.collections.iter().enumerate() {
            items.push(TreeItem::Collection(ci));
            if self.expanded.get(ci).copied().unwrap_or(false) {
                for ri in 0..col.requests.len() {
                    items.push(TreeItem::Request {
                        collection: ci,
                        request: ri,
                    });
                }
            }
        }
        items
    }

    pub fn move_up(&mut self) {
        let tree = self.visible_tree();
        if tree.is_empty() {
            return;
        }
        self.selected = match self.selected {
            None => Some(*tree.last().unwrap()),
            Some(cur) => {
                let pos = tree.iter().position(|i| *i == cur).unwrap_or(0);
                Some(tree[pos.saturating_sub(1)])
            }
        };
    }

    pub fn move_down(&mut self) {
        let tree = self.visible_tree();
        if tree.is_empty() {
            return;
        }
        self.selected = match self.selected {
            None => Some(tree[0]),
            Some(cur) => {
                let pos = tree.iter().position(|i| *i == cur).unwrap_or(0);
                let next = (pos + 1).min(tree.len() - 1);
                Some(tree[next])
            }
        };
    }

    pub fn toggle_expand(&mut self) {
        if let Some(TreeItem::Collection(ci)) = self.selected {
            if let Some(flag) = self.expanded.get_mut(ci) {
                *flag = !*flag;
            }
        }
    }

    /// Load the selected request into the editor.
    pub fn load_selected_request(&mut self) {
        if let Some(TreeItem::Request {
            collection: ci,
            request: ri,
        }) = self.selected
        {
            if let Some(req) = self
                .collections
                .get(ci)
                .and_then(|c| c.requests.get(ri))
            {
                self.editing = Some(EditingRequest::from_saved(ci, ri, req));
                self.response = None;
                self.focus = AppFocus::RequestLine;
            }
        }
    }

    /// Return the selected collection index (works for both Collection and Request items).
    pub fn selected_collection_index(&self) -> Option<usize> {
        match self.selected {
            Some(TreeItem::Collection(ci)) => Some(ci),
            Some(TreeItem::Request { collection: ci, .. }) => Some(ci),
            None => None,
        }
    }
}
