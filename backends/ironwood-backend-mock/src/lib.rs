use std::cell::RefCell;

use ironwood_runtime::backend::{EventCallback, PlatformBackend, PropValue};
use ironwood_runtime::view_id::ViewId;

#[derive(Debug, Clone)]
pub enum RecordedCall {
    CreateView { id: ViewId, tag: String },
    RemoveView { id: ViewId },
    SetProp { id: ViewId, key: String, value: String },
    SetFrame { id: ViewId, x: f32, y: f32, w: f32, h: f32 },
    InsertChild { parent: ViewId, child: ViewId, index: u32 },
    RemoveChild { parent: ViewId, child: ViewId },
    MoveChild { parent: ViewId, child: ViewId, new_index: u32 },
    SetContentSize { id: ViewId, w: f32, h: f32 },
    MeasureText { text: String },
    SetEventCallback,
    MakeFirstResponder { id: ViewId },
    SetWindowProp { key: String, value: String },
    RunLoop,
    StopLoop,
    WakeMainThread,
    Destroy,
    AnimateProp { id: ViewId, key: String, value: String, duration_ms: u32, easing: String },
}

pub struct MockBackend {
    calls: RefCell<Vec<RecordedCall>>,
    text_sizes: RefCell<std::collections::HashMap<String, (f32, f32)>>,
    event_callback: RefCell<Option<EventCallback>>,
}

impl MockBackend {
    pub fn new() -> Self {
        Self {
            calls: RefCell::new(Vec::new()),
            text_sizes: RefCell::new(std::collections::HashMap::new()),
            event_callback: RefCell::new(None),
        }
    }

    pub fn fire_event(&self, json: &str) {
        if let Some(ref cb) = *self.event_callback.borrow() {
            cb(json);
        }
    }

    pub fn calls(&self) -> Vec<RecordedCall> {
        self.calls.borrow().clone()
    }

    pub fn take_calls(&self) -> Vec<RecordedCall> {
        std::mem::take(&mut *self.calls.borrow_mut())
    }

    pub fn clear(&self) {
        self.calls.borrow_mut().clear();
    }

    pub fn set_text_size(&self, text: &str, size: (f32, f32)) {
        self.text_sizes
            .borrow_mut()
            .insert(text.to_string(), size);
    }
}

impl Default for MockBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl PlatformBackend for MockBackend {
    fn create_view(&self, id: ViewId, tag: &str) {
        self.calls.borrow_mut().push(RecordedCall::CreateView {
            id,
            tag: tag.to_string(),
        });
    }

    fn remove_view(&self, id: ViewId) {
        self.calls
            .borrow_mut()
            .push(RecordedCall::RemoveView { id });
    }

    fn set_prop(&self, id: ViewId, key: &str, value: PropValue) {
        self.calls.borrow_mut().push(RecordedCall::SetProp {
            id,
            key: key.to_string(),
            value: value.to_string(),
        });
    }

    fn set_frame(&self, id: ViewId, x: f32, y: f32, w: f32, h: f32) {
        self.calls
            .borrow_mut()
            .push(RecordedCall::SetFrame { id, x, y, w, h });
    }

    fn insert_child(&self, parent: ViewId, child: ViewId, index: u32) {
        self.calls.borrow_mut().push(RecordedCall::InsertChild {
            parent,
            child,
            index,
        });
    }

    fn remove_child(&self, parent: ViewId, child: ViewId) {
        self.calls
            .borrow_mut()
            .push(RecordedCall::RemoveChild { parent, child });
    }

    fn move_child(&self, parent: ViewId, child: ViewId, new_index: u32) {
        self.calls.borrow_mut().push(RecordedCall::MoveChild {
            parent,
            child,
            new_index,
        });
    }

    fn set_content_size(&self, id: ViewId, w: f32, h: f32) {
        self.calls
            .borrow_mut()
            .push(RecordedCall::SetContentSize { id, w, h });
    }

    fn measure_text(
        &self,
        text: &str,
        _font_family: &str,
        _font_size: f32,
        _font_weight: u16,
        _max_width: f32,
    ) -> (f32, f32) {
        self.calls.borrow_mut().push(RecordedCall::MeasureText {
            text: text.to_string(),
        });
        self.text_sizes
            .borrow()
            .get(text)
            .copied()
            .unwrap_or((10.0 * text.len() as f32, 16.0))
    }

    fn set_event_callback(&self, callback: EventCallback) {
        self.calls
            .borrow_mut()
            .push(RecordedCall::SetEventCallback);
        *self.event_callback.borrow_mut() = Some(callback);
    }

    fn make_first_responder(&self, id: ViewId) {
        self.calls
            .borrow_mut()
            .push(RecordedCall::MakeFirstResponder { id });
    }

    fn set_window_prop(&self, key: &str, value: PropValue) {
        self.calls.borrow_mut().push(RecordedCall::SetWindowProp {
            key: key.to_string(),
            value: value.to_string(),
        });
    }

    fn run_loop(&self) {
        self.calls.borrow_mut().push(RecordedCall::RunLoop);
    }

    fn stop_loop(&self) {
        self.calls.borrow_mut().push(RecordedCall::StopLoop);
    }

    fn wake_main_thread(&self) {
        self.calls.borrow_mut().push(RecordedCall::WakeMainThread);
    }

    fn animate_prop(
        &self,
        id: ViewId,
        key: &str,
        value: PropValue,
        duration_ms: u32,
        easing: &str,
    ) {
        self.calls.borrow_mut().push(RecordedCall::AnimateProp {
            id,
            key: key.to_string(),
            value: value.to_string(),
            duration_ms,
            easing: easing.to_string(),
        });
    }

    fn destroy(&self) {
        self.calls.borrow_mut().push(RecordedCall::Destroy);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ironwood_runtime::backend::PropValue;
    use std::rc::Rc;

    #[test]
    fn mock_records_calls() {
        let backend = MockBackend::new();
        let id = ViewId::next();
        backend.create_view(id, "text");
        backend.set_prop(id, "text", PropValue::String("hello".into()));

        let calls = backend.calls();
        assert_eq!(calls.len(), 2);
        assert!(matches!(&calls[0], RecordedCall::CreateView { tag, .. } if tag == "text"));
        assert!(matches!(&calls[1], RecordedCall::SetProp { key, value, .. } if key == "text" && value == "hello"));
    }

    #[test]
    fn mock_measure_text_default() {
        let backend = MockBackend::new();
        let (w, h) = backend.measure_text("Hello", "", 14.0, 400, 0.0);
        assert_eq!(w, 50.0); // 10 * 5 chars
        assert_eq!(h, 16.0);
    }

    #[test]
    fn app_mount_counter() {
        ironwood_core::runtime::Runtime::reset();
        let backend = Rc::new(MockBackend::new());
        let b = backend.clone();

        let cx = ironwood_runtime::cx::Cx::new(backend.clone(), ViewId::ROOT);
        let count = cx.signal(0i32);
        let label = cx.memo(move || format!("Count: {}", count.get()));
        let _root = cx.v_stack(vec![
            cx.text(label),
            cx.button("Ping", move || count.update(|n| n + 1)),
        ]);

        let calls = b.calls();
        let create_calls: Vec<_> = calls
            .iter()
            .filter(|c| matches!(c, RecordedCall::CreateView { .. }))
            .collect();
        assert_eq!(create_calls.len(), 3); // text + button + v_stack

        let text_props: Vec<_> = calls
            .iter()
            .filter(|c| matches!(c, RecordedCall::SetProp { key, .. } if key == "text"))
            .collect();
        assert!(text_props.len() >= 1);
    }

    #[test]
    fn mount_and_click_updates_text_and_relayouts() {
        ironwood_core::runtime::Runtime::reset();
        let backend = Rc::new(MockBackend::new());
        let b = backend.clone();

        fn counter(cx: &ironwood_runtime::cx::Cx) -> ironwood_runtime::view_node::ViewNode {
            let count = cx.signal(0i32);
            let label = cx.memo(move || format!("Count: {}", count.get()));
            cx.v_stack(vec![
                cx.text(label),
                cx.button("Inc", move || count.update(|n| n + 1)),
            ])
        }

        let app = ironwood_runtime::app::App::from_rc(backend).mount(counter);

        // Find the button view_id from recorded calls
        let calls = b.calls();
        let button_id = calls.iter().find_map(|c| {
            if let RecordedCall::SetProp { id, key, value } = c {
                if key == "title" && value == "Inc" {
                    return Some(id.0);
                }
            }
            None
        }).expect("Button should have been created with title 'Inc'");

        // Clear calls, fire click
        b.clear();
        let event = format!(r#"{{"view_id":{},"type":"click"}}"#, button_id);
        b.fire_event(&event);

        // Verify text was updated to "Count: 1"
        let calls = b.calls();
        let text_update = calls.iter().any(|c| {
            matches!(c, RecordedCall::SetProp { key, value, .. } if key == "text" && value == "Count: 1")
        });
        assert!(text_update, "Text should update to 'Count: 1' after click");

        // Verify relayout ran (measure_text called during recomputation)
        let measure_calls: Vec<_> = calls
            .iter()
            .filter(|c| matches!(c, RecordedCall::MeasureText { .. }))
            .collect();
        assert!(!measure_calls.is_empty(), "Relayout should call measure_text");

        drop(app);
    }

    #[test]
    fn button_inside_for_each_fires_click() {
        ironwood_core::runtime::Runtime::reset();
        let backend = Rc::new(MockBackend::new());
        let b = backend.clone();

        fn todo_list(cx: &ironwood_runtime::cx::Cx) -> ironwood_runtime::view_node::ViewNode {
            let items = cx.signal(vec![1u32, 2, 3]);
            let clicked = cx.signal(0u32);
            let label = cx.memo(move || format!("clicked:{}", clicked.get()));

            cx.v_stack(vec![
                cx.text(label),
                cx.for_each(
                    move || items.get(),
                    |i| *i,
                    move |cx, item| {
                        let id = *item;
                        cx.button(&format!("btn-{id}"), move || {
                            clicked.set(id);
                        })
                    },
                ),
            ])
        }

        let app = ironwood_runtime::app::App::from_rc(backend).mount(todo_list);

        let calls = b.calls();
        let btn2_id = calls.iter().find_map(|c| {
            if let RecordedCall::SetProp { id, key, value } = c {
                if key == "title" && value == "btn-2" {
                    return Some(id.0);
                }
            }
            None
        }).expect("btn-2 should exist");

        b.clear();
        b.fire_event(&format!(r#"{{"view_id":{},"type":"click"}}"#, btn2_id));

        let updated = b.calls().iter().any(|c| {
            matches!(c, RecordedCall::SetProp { key, value, .. } if key == "text" && value == "clicked:2")
        });
        assert!(updated, "Clicking button inside for_each should update signal");

        drop(app);
    }

    #[test]
    fn child_component_button_shares_handlers() {
        ironwood_core::runtime::Runtime::reset();
        let backend = Rc::new(MockBackend::new());
        let b = backend.clone();

        fn inner(cx: &ironwood_runtime::cx::Cx, count: ironwood_core::signal::Signal<i32>) -> ironwood_runtime::view_node::ViewNode {
            cx.button("ChildBtn", move || count.update(|n| n + 10))
        }

        fn outer(cx: &ironwood_runtime::cx::Cx) -> ironwood_runtime::view_node::ViewNode {
            let count = cx.signal(0i32);
            let label = cx.memo(move || format!("{}", count.get()));
            cx.v_stack(vec![
                cx.text(label),
                cx.component(|child_cx| inner(child_cx, count)),
            ])
        }

        let app = ironwood_runtime::app::App::from_rc(backend).mount(outer);

        let calls = b.calls();
        let button_id = calls.iter().find_map(|c| {
            if let RecordedCall::SetProp { id, key, value } = c {
                if key == "title" && value == "ChildBtn" {
                    return Some(id.0);
                }
            }
            None
        }).expect("ChildBtn should exist");

        b.clear();
        b.fire_event(&format!(r#"{{"view_id":{},"type":"click"}}"#, button_id));

        let updated = b.calls().iter().any(|c| {
            matches!(c, RecordedCall::SetProp { key, value, .. } if key == "text" && value == "10")
        });
        assert!(updated, "Button in child component should update shared signal");

        drop(app);
    }
}
