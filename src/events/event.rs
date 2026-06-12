use crossterm::event::Event as CrosstermEvent;

#[derive(Debug, Clone)]
pub enum Event {
    Tick,
    Crossterm(CrosstermEvent),
    App(AppEvent),
}

#[derive(Debug, Clone)]
pub enum AppEvent {
    // Navigation
    MoveUp,
    MoveDown,
    // List interactions
    ToggleExpand,
    LoadRequest,
    NewRequest,
    NewCollection,
    DeleteSelected,
    // Collection config
    OpenCollectionConfig,
    SaveCollectionConfig,
    CancelCollectionConfig,
    NextConfigField,
    // Request editing
    CycleMethod,
    NextTab,
    PrevTab,
    SendRequest,
    SaveRequest,
    // Focus
    NextPane,
    PrevPane,
    // Text input
    AddChar(char),
    RemoveChar,
    // Response scroll
    ScrollUp,
    ScrollDown,
    // HTTP response arrived
    ResponseReceived {
        status: u16,
        body: String,
        elapsed_ms: u64,
    },
    HttpError(String),
    // System
    DismissError,
    Quit,
}
