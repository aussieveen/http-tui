use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::events::event::AppEvent;

use super::{key_context::KeyContext::*, key_event_map::KeyEventMap};

pub fn register_bindings(map: &mut KeyEventMap) {
    // --- Global ---
    map.add_static(Global, KeyCode::Char('q'), KeyModifiers::NONE, AppEvent::Quit);
    map.add_static(Global, KeyCode::Tab, KeyModifiers::NONE, AppEvent::NextPane);
    map.add_static(Global, KeyCode::BackTab, KeyModifiers::SHIFT, AppEvent::PrevPane);

    // --- Error popup ---
    map.add_static(ErrorPopup, KeyCode::Esc, KeyModifiers::NONE, AppEvent::DismissError);
    map.add_static(ErrorPopup, KeyCode::Char('d'), KeyModifiers::NONE, AppEvent::DismissError);

    // --- List (sidebar tree) ---
    map.add_static(List, KeyCode::Up, KeyModifiers::NONE, AppEvent::MoveUp);
    map.add_static(List, KeyCode::Down, KeyModifiers::NONE, AppEvent::MoveDown);
    map.add_static(List, KeyCode::Char('k'), KeyModifiers::NONE, AppEvent::MoveUp);
    map.add_static(List, KeyCode::Char('j'), KeyModifiers::NONE, AppEvent::MoveDown);
    map.add_static(List, KeyCode::Enter, KeyModifiers::NONE, AppEvent::ToggleExpand);
    map.add_static(List, KeyCode::Char(' '), KeyModifiers::NONE, AppEvent::ToggleExpand);
    map.add_static(List, KeyCode::Char('l'), KeyModifiers::NONE, AppEvent::LoadRequest);
    map.add_static(List, KeyCode::Right, KeyModifiers::NONE, AppEvent::LoadRequest);
    map.add_static(List, KeyCode::Char('n'), KeyModifiers::NONE, AppEvent::NewRequest);
    map.add_static(List, KeyCode::Char('c'), KeyModifiers::NONE, AppEvent::NewCollection);
    map.add_static(List, KeyCode::Char('e'), KeyModifiers::NONE, AppEvent::OpenCollectionConfig);
    map.add_static(List, KeyCode::Char('d'), KeyModifiers::NONE, AppEvent::DeleteSelected);

    // --- Collection Config ---
    map.add_static(CollectionConfig, KeyCode::Enter, KeyModifiers::NONE, AppEvent::SaveCollectionConfig);
    map.add_static(CollectionConfig, KeyCode::Esc, KeyModifiers::NONE, AppEvent::CancelCollectionConfig);
    map.add_static(CollectionConfig, KeyCode::Tab, KeyModifiers::NONE, AppEvent::NextConfigField);
    map.add_static(CollectionConfig, KeyCode::Backspace, KeyModifiers::NONE, AppEvent::RemoveChar);
    map.add_dynamic(CollectionConfig, config_char_input);

    // --- RequestLine ---
    map.add_static(RequestLine, KeyCode::Char('m'), KeyModifiers::NONE, AppEvent::CycleMethod);
    map.add_static(RequestLine, KeyCode::Char('s'), KeyModifiers::NONE, AppEvent::SendRequest);
    map.add_static(RequestLine, KeyCode::Char('S'), KeyModifiers::SHIFT, AppEvent::SaveRequest);
    map.add_static(RequestLine, KeyCode::Esc, KeyModifiers::NONE, AppEvent::NextPane);
    map.add_static(RequestLine, KeyCode::Backspace, KeyModifiers::NONE, AppEvent::RemoveChar);
    map.add_dynamic(RequestLine, path_char_input);

    // --- TabsArea ---
    map.add_static(TabsArea, KeyCode::Char('['), KeyModifiers::NONE, AppEvent::PrevTab);
    map.add_static(TabsArea, KeyCode::Char(']'), KeyModifiers::NONE, AppEvent::NextTab);
    map.add_static(TabsArea, KeyCode::Backspace, KeyModifiers::NONE, AppEvent::RemoveChar);
    map.add_static(TabsArea, KeyCode::Esc, KeyModifiers::NONE, AppEvent::NextPane);
    map.add_dynamic(TabsArea, tabs_char_input);

    // --- Response ---
    map.add_static(Response, KeyCode::Up, KeyModifiers::NONE, AppEvent::ScrollUp);
    map.add_static(Response, KeyCode::Down, KeyModifiers::NONE, AppEvent::ScrollDown);
    map.add_static(Response, KeyCode::Char('k'), KeyModifiers::NONE, AppEvent::ScrollUp);
    map.add_static(Response, KeyCode::Char('j'), KeyModifiers::NONE, AppEvent::ScrollDown);
    map.add_static(Response, KeyCode::Esc, KeyModifiers::NONE, AppEvent::NextPane);
}

fn config_char_input(key: KeyEvent) -> Option<AppEvent> {
    if let KeyCode::Char(c) = key.code
        && (key.modifiers == KeyModifiers::NONE || key.modifiers == KeyModifiers::SHIFT)
    {
        return Some(AppEvent::AddChar(c));
    }
    None
}

fn path_char_input(key: KeyEvent) -> Option<AppEvent> {
    if let KeyCode::Char(c) = key.code
        && (key.modifiers == KeyModifiers::NONE || key.modifiers == KeyModifiers::SHIFT)
        // 'm' and 's'/'S' are handled as static bindings above
        && c != 'm' && c != 's'
    {
        return Some(AppEvent::AddChar(c));
    }
    None
}

fn tabs_char_input(key: KeyEvent) -> Option<AppEvent> {
    if let KeyCode::Char(c) = key.code
        && (key.modifiers == KeyModifiers::NONE || key.modifiers == KeyModifiers::SHIFT)
        && c != '[' && c != ']'
    {
        return Some(AppEvent::AddChar(c));
    }
    None
}
