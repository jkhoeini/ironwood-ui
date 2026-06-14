fn main() {
    println!("Todo example — requires a platform backend to run.");
}

#[cfg(test)]
mod tests {
    use ironwood_ui::prelude::*;
    use example_todo::todo_app;
    use ironwood_backend_mock::{MockBackend, RecordedCall};
    use std::rc::Rc;

    #[test]
    fn todo_mounts() {
        ironwood_core::runtime::Runtime::reset();
        let backend = Rc::new(MockBackend::new());
        let cx = Cx::new(backend.clone(), ironwood_ui::ViewId::ROOT);
        let _root = todo_app(&cx);

        let calls = backend.calls();
        let creates: Vec<_> = calls
            .iter()
            .filter(|c| matches!(c, RecordedCall::CreateView { .. }))
            .collect();
        assert!(creates.len() >= 8, "Should create multiple views");
    }
}
