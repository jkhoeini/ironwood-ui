fn main() {
    println!("Showcase example — requires a platform backend to run.");
}

#[cfg(test)]
mod tests {
    use ironwood_ui::prelude::*;
    use example_showcase::showcase;
    use ironwood_backend_mock::{MockBackend, RecordedCall};
    use std::rc::Rc;

    #[test]
    fn showcase_mounts_all_sections() {
        ironwood_core::runtime::Runtime::reset();
        let backend = Rc::new(MockBackend::new());
        let cx = Cx::new(backend.clone(), ironwood_ui::ViewId::ROOT);
        let _root = showcase(&cx);

        let calls = backend.calls();
        let create_count = calls
            .iter()
            .filter(|c| matches!(c, RecordedCall::CreateView { .. }))
            .count();
        assert!(create_count > 30, "Showcase should create many views, got {create_count}");
    }
}
