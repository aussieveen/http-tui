#[derive(Eq, Hash, PartialEq, Clone, Debug)]
pub enum KeyContext {
    /// Always-active bindings.
    Global,
    /// Navigating the collections/requests sidebar tree.
    List,
    /// Editing collection config in the content area.
    CollectionConfig,
    /// Editing the method/path request line.
    RequestLine,
    /// Editing headers/body/params tabs.
    TabsArea,
    /// Scrolling the response panel.
    Response,
    /// Error overlay is active.
    ErrorPopup,
}
