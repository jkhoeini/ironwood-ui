fn main() {
    println!("Settings example — requires a platform backend to run.");
    println!("Use `cargo test -p example-settings` to verify logic.");
}

#[cfg(test)]
mod tests {
    use ironwood_ui::prelude::*;
    use example_settings::settings_app;
    use ironwood_backend_mock::{MockBackend, RecordedCall};
    use std::rc::Rc;

    #[test]
    fn settings_mounts_with_all_sections() {
        ironwood_core::runtime::Runtime::reset();
        let backend = Rc::new(MockBackend::new());
        let cx = Cx::new(backend.clone(), ironwood_ui::ViewId::ROOT);
        let _root = settings_app(&cx);

        let calls = backend.calls();
        let create_count = calls
            .iter()
            .filter(|c| matches!(c, RecordedCall::CreateView { .. }))
            .count();
        assert!(create_count > 40, "Settings should create many views, got {create_count}");

        let has_menu = calls.iter().any(|c| matches!(c,
            RecordedCall::SetProp { key, .. } if key == "menu_bar"
        ));
        assert!(has_menu, "Should set up menu bar");

        let has_splitview = calls.iter().any(|c| matches!(c,
            RecordedCall::CreateView { tag, .. } if tag == "splitview"
        ));
        assert!(has_splitview, "Should create split view layout");
    }

    #[test]
    fn settings_has_search_field() {
        ironwood_core::runtime::Runtime::reset();
        let backend = Rc::new(MockBackend::new());
        let cx = Cx::new(backend.clone(), ironwood_ui::ViewId::ROOT);
        let _root = settings_app(&cx);

        let has_search = backend.calls().iter().any(|c| matches!(c,
            RecordedCall::CreateView { tag, .. } if tag == "searchfield"
        ));
        assert!(has_search, "Sidebar should have search field");
    }

    #[test]
    fn settings_general_tab_has_toggle() {
        ironwood_core::runtime::Runtime::reset();
        let backend = Rc::new(MockBackend::new());
        let cx = Cx::new(backend.clone(), ironwood_ui::ViewId::ROOT);
        let _root = settings_app(&cx);

        let has_toggle = backend.calls().iter().any(|c| matches!(c,
            RecordedCall::SetProp { key, value, .. } if key == "title" && value == "Auto-save"
        ));
        assert!(has_toggle, "General tab should show auto-save toggle");
    }
}
