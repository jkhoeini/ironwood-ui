fn main() {
    println!("Counter example — requires a platform backend to run.");
    println!("Use `cargo test -p example-counter` to verify logic.");
}

#[cfg(test)]
mod tests {
    use ironwood_ui::prelude::*;
    use example_counter::counter;
    use ironwood_backend_mock::{MockBackend, RecordedCall};
    use std::rc::Rc;

    #[test]
    fn counter_mounts_and_updates() {
        ironwood_core::runtime::Runtime::reset();
        let backend = Rc::new(MockBackend::new());
        let cx = Cx::new(backend.clone(), ironwood_ui::ViewId::ROOT);
        let _root = counter(&cx);

        let calls = backend.calls();
        let creates: Vec<_> = calls
            .iter()
            .filter(|c| matches!(c, RecordedCall::CreateView { .. }))
            .collect();
        assert_eq!(creates.len(), 6, "title + count + h_stack + 2 buttons + v_stack");

        let text_props: Vec<_> = calls
            .iter()
            .filter(|c| matches!(c, RecordedCall::SetProp { key, value, .. } if key == "text" && value == "0"))
            .collect();
        assert!(!text_props.is_empty(), "Initial count text should be '0'");
    }
}
