fn main() {
    println!("Timer example — requires a platform backend to run.");
    println!("Background thread + crossbeam channel integration needed for real timer.");
}

#[cfg(test)]
mod tests {
    use ironwood_ui::prelude::*;
    use example_timer::timer;
    use ironwood_backend_mock::{MockBackend, RecordedCall};
    use std::rc::Rc;

    #[test]
    fn timer_mounts() {
        ironwood_core::runtime::Runtime::reset();
        let backend = Rc::new(MockBackend::new());
        let cx = Cx::new(backend.clone(), ironwood_ui::ViewId::ROOT);
        let _root = timer(&cx);

        let calls = backend.calls();
        let creates: Vec<_> = calls
            .iter()
            .filter(|c| matches!(c, RecordedCall::CreateView { .. }))
            .collect();
        assert_eq!(creates.len(), 7, "title + display + 3 buttons + h_stack + v_stack");
    }
}
