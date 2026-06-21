use std::cell::Cell;
use std::rc::Rc;

use ironwood_core::runtime::Runtime;
use ironwood_core::signal::Signal;
use ironwood_runtime::cx::{Cx, DatePickerMode, ProgressValue};
use ironwood_runtime::view_id::ViewId;

fn mock_cx() -> (Cx, Rc<ironwood_backend_mock::MockBackend>) {
    Runtime::reset();
    let backend = Rc::new(ironwood_backend_mock::MockBackend::new());
    let cx = Cx::new(backend.clone(), ViewId::ROOT);
    (cx, backend)
}

use ironwood_backend_mock::RecordedCall;

#[test]
fn cx_signal_creates_and_tracks_in_scope() {
    let (cx, _backend) = mock_cx();
    let sig = cx.signal(42i32);
    assert_eq!(sig.get(), 42);
    sig.set(99);
    assert_eq!(sig.get(), 99);
}

#[test]
fn cx_text_static_sets_prop() {
    let (cx, backend) = mock_cx();
    let _node = cx.text("hello");

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::CreateView { tag, .. } if tag == "text"
    )));
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "text" && value == "hello"
    )));
}

#[test]
fn cx_text_reactive_updates_on_signal_change() {
    let (cx, backend) = mock_cx();
    let label = cx.signal("initial".to_string());
    let _node = cx.text(label);

    // Initial set_prop
    let calls = backend.calls();
    let text_props: Vec<_> = calls
        .iter()
        .filter(|c| matches!(c, RecordedCall::SetProp { key, .. } if key == "text"))
        .collect();
    // Effect runs immediately on creation + initial static set = at least 1 set_prop
    assert!(!text_props.is_empty(), "Should have initial text prop");

    backend.clear();
    label.set("updated".to_string());

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "text" && value == "updated"
    )), "Reactive text should update backend on signal change");
}

#[test]
fn cx_button_creates_view_and_sets_title() {
    let (cx, backend) = mock_cx();
    let _node = cx.button("Click me", || {});

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::CreateView { tag, .. } if tag == "button"
    )));
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "title" && value == "Click me"
    )));
}

#[test]
fn cx_v_stack_inserts_children_in_order() {
    let (cx, backend) = mock_cx();
    let _node = cx.v_stack(vec![
        cx.text("a"),
        cx.text("b"),
        cx.text("c"),
    ]);

    let calls = backend.calls();
    let inserts: Vec<_> = calls
        .iter()
        .filter(|c| matches!(c, RecordedCall::InsertChild { .. }))
        .collect();
    assert_eq!(inserts.len(), 3);

    // Verify indices are 0, 1, 2
    for (i, call) in inserts.iter().enumerate() {
        if let RecordedCall::InsertChild { index, .. } = call {
            assert_eq!(*index, i as u32, "Child {i} should have index {i}");
        }
    }
}

#[test]
fn cx_text_field_syncs_with_signal() {
    let (cx, backend) = mock_cx();
    let value = cx.signal("hello".to_string());
    let _node = cx.text_field(value, "placeholder");

    // Verify initial props
    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "placeholder" && value == "placeholder"
    )));
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "text" && value == "hello"
    )));

    // Change signal, verify backend update
    backend.clear();
    value.set("world".to_string());

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "text" && value == "world"
    )), "text_field should update backend when signal changes");
}

#[test]
fn cx_show_toggles_child_view() {
    let (cx, backend) = mock_cx();
    let visible = cx.signal(true);
    let _node = cx.show(move || visible.get(), |cx| cx.text("conditional"));

    // Should have created the child (visible=true on init)
    let calls = backend.calls();
    let text_creates: Vec<_> = calls
        .iter()
        .filter(|c| matches!(c, RecordedCall::CreateView { tag, .. } if tag == "text"))
        .collect();
    assert!(!text_creates.is_empty(), "Child should be created when visible=true");

    backend.clear();
    visible.set(false);

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c, RecordedCall::RemoveView { .. })),
        "Child should be removed when visible=false");

    backend.clear();
    visible.set(true);

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c, RecordedCall::CreateView { tag, .. } if tag == "text")),
        "Child should be recreated when visible=true again");
}

#[test]
fn cx_component_child_scope_disposed_on_parent_drop() {
    Runtime::reset();
    let backend = Rc::new(ironwood_backend_mock::MockBackend::new());
    let sig = ironwood_core::signal::Signal::<i32>::new(
        Runtime::with(|rt| rt.create_signal(0i32))
    );
    let counter = Rc::new(Cell::new(0u32));
    let cc = counter.clone();

    {
        let cx = Cx::new(backend.clone(), ViewId::ROOT);
        let _root = cx.component(|child_cx| {
            let cc2 = cc.clone();
            child_cx.effect(move || {
                let _ = sig.get();
                cc2.set(cc2.get() + 1);
            });
            child_cx.text("child")
        });

        assert_eq!(counter.get(), 1);
        sig.set(1);
        assert_eq!(counter.get(), 2);
    } // cx dropped — child scope disposed

    sig.set(2);
    assert_eq!(counter.get(), 2, "Effect should not fire after parent scope drop");
}

#[test]
fn cx_scroll_wraps_child() {
    let (cx, backend) = mock_cx();
    let _node = cx.scroll(cx.text("content"));

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::CreateView { tag, .. } if tag == "scroll"
    )));
    let inserts: Vec<_> = calls
        .iter()
        .filter(|c| matches!(c, RecordedCall::InsertChild { .. }))
        .collect();
    assert!(!inserts.is_empty(), "scroll should insert child");
}

#[test]
fn cx_spacer_and_divider_create_views() {
    let (cx, backend) = mock_cx();
    let _s = cx.spacer();
    let _d = cx.divider();

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::CreateView { tag, .. } if tag == "spacer"
    )));
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::CreateView { tag, .. } if tag == "divider"
    )));
}

#[test]
fn cx_memo_text_updates_reactively() {
    let (cx, backend) = mock_cx();
    let count = cx.signal(0i32);
    let label = cx.memo(move || format!("Count: {}", count.get()));
    let _node = cx.text(label);

    backend.clear();
    count.set(5);

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "text" && value == "Count: 5"
    )), "Memo-backed text should update on signal change");
}

#[test]
fn for_each_initial_render() {
    let (cx, backend) = mock_cx();
    let items = cx.signal(vec![1u32, 2, 3]);
    let _node = cx.for_each(move || items.get(), |i| *i, |cx, i| {
        cx.text(format!("Item {i}"))
    });

    let calls = backend.calls();
    let text_creates: Vec<_> = calls
        .iter()
        .filter(|c| matches!(c, RecordedCall::CreateView { tag, .. } if tag == "text"))
        .collect();
    assert_eq!(text_creates.len(), 3, "Should create 3 text views");

    let inserts: Vec<_> = calls
        .iter()
        .filter(|c| matches!(c, RecordedCall::InsertChild { .. }))
        .collect();
    assert_eq!(inserts.len(), 3, "Should insert 3 children");
}

#[test]
fn for_each_append_item() {
    let (cx, backend) = mock_cx();
    let items = cx.signal(vec![1u32, 2]);
    let _node = cx.for_each(move || items.get(), |i| *i, |cx, i| {
        cx.text(format!("Item {i}"))
    });

    backend.clear();
    items.set(vec![1, 2, 3]);

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c, RecordedCall::CreateView { tag, .. } if tag == "text")),
        "Should create new view for appended item");
    assert!(calls.iter().any(|c| matches!(c, RecordedCall::InsertChild { .. })),
        "Should insert the new child");
}

#[test]
fn for_each_remove_item() {
    let (cx, backend) = mock_cx();
    let items = cx.signal(vec![1u32, 2, 3]);
    let _node = cx.for_each(move || items.get(), |i| *i, |cx, i| {
        cx.text(format!("Item {i}"))
    });

    backend.clear();
    items.set(vec![1, 3]);

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c, RecordedCall::RemoveView { .. })),
        "Should remove the deleted item's view");
}

#[test]
fn for_each_reorder_items() {
    let (cx, backend) = mock_cx();
    let items = cx.signal(vec![1u32, 2, 3]);
    let _node = cx.for_each(move || items.get(), |i| *i, |cx, i| {
        cx.text(format!("Item {i}"))
    });

    backend.clear();
    items.set(vec![3, 1, 2]);

    let calls = backend.calls();
    let has_move = calls.iter().any(|c| matches!(c,
        RecordedCall::RemoveChild { .. } | RecordedCall::InsertChild { .. }
    ));
    assert!(has_move, "Reordering should produce move operations: {calls:?}");
    // No new creates — existing views should be reused
    let creates: Vec<_> = calls
        .iter()
        .filter(|c| matches!(c, RecordedCall::CreateView { .. }))
        .collect();
    assert_eq!(creates.len(), 0, "Reorder should not create new views");
}

#[test]
fn for_each_replace_all() {
    let (cx, backend) = mock_cx();
    let items = cx.signal(vec![1u32, 2]);
    let _node = cx.for_each(move || items.get(), |i| *i, |cx, i| {
        cx.text(format!("Item {i}"))
    });

    backend.clear();
    items.set(vec![4, 5, 6]);

    let calls = backend.calls();
    let removes: Vec<_> = calls
        .iter()
        .filter(|c| matches!(c, RecordedCall::RemoveView { .. }))
        .collect();
    let creates: Vec<_> = calls
        .iter()
        .filter(|c| matches!(c, RecordedCall::CreateView { .. }))
        .collect();
    assert_eq!(removes.len(), 2, "Should remove old items");
    assert_eq!(creates.len(), 3, "Should create new items");
}

#[test]
fn for_each_empty_to_populated() {
    let (cx, backend) = mock_cx();
    let items: Signal<Vec<u32>> = cx.signal(vec![]);
    let _node = cx.for_each(move || items.get(), |i| *i, |cx, i| {
        cx.text(format!("Item {i}"))
    });

    let initial_calls = backend.calls();
    let initial_creates: Vec<_> = initial_calls
        .iter()
        .filter(|c| matches!(c, RecordedCall::CreateView { tag, .. } if tag == "text"))
        .collect();
    assert_eq!(initial_creates.len(), 0, "Empty list should create no text views");

    backend.clear();
    items.set(vec![1, 2]);

    let calls = backend.calls();
    let creates: Vec<_> = calls
        .iter()
        .filter(|c| matches!(c, RecordedCall::CreateView { tag, .. } if tag == "text"))
        .collect();
    assert_eq!(creates.len(), 2, "Should create views when list becomes populated");
}

#[test]
fn for_each_multi_move_correct_order() {
    let (cx, backend) = mock_cx();
    let items = cx.signal(vec![1u32, 2, 3, 4]);
    let _node = cx.for_each(move || items.get(), |i| *i, |cx, i| {
        cx.text(format!("Item {i}"))
    });

    backend.clear();
    // Reverse order — requires multiple moves
    items.set(vec![4, 3, 2, 1]);

    let calls = backend.calls();
    // Should have no creates or removes (same set of keys)
    let creates: Vec<_> = calls.iter().filter(|c| matches!(c, RecordedCall::CreateView { .. })).collect();
    let removes: Vec<_> = calls.iter().filter(|c| matches!(c, RecordedCall::RemoveView { .. })).collect();
    assert_eq!(creates.len(), 0, "Same keys — no new views");
    assert_eq!(removes.len(), 0, "Same keys — no removed views");

    // Verify the final insert_child calls produce correct order
    let inserts: Vec<_> = calls
        .iter()
        .filter_map(|c| match c {
            RecordedCall::InsertChild { index, .. } => Some(*index),
            _ => None,
        })
        .collect();
    // After remove_child for all surviving, re-insert at 0,1,2,3
    assert_eq!(inserts, vec![0, 1, 2, 3], "Should re-insert in sequential order: {calls:?}");
}

#[test]
fn for_each_insert_and_move_same_update() {
    let (cx, backend) = mock_cx();
    let items = cx.signal(vec![1u32, 2, 3]);
    let _node = cx.for_each(move || items.get(), |i| *i, |cx, i| {
        cx.text(format!("Item {i}"))
    });

    backend.clear();
    // Move 3 to front AND insert new item 4 — both Insert + Move in same diff
    items.set(vec![3, 4, 1, 2]);

    let calls = backend.calls();
    // New item 4 must be created
    let creates: Vec<_> = calls
        .iter()
        .filter(|c| matches!(c, RecordedCall::CreateView { tag, .. } if tag == "text"))
        .collect();
    assert_eq!(creates.len(), 1, "Should create exactly one new view for item 4");

    // Item 4 must be inserted into the container
    let inserts: Vec<_> = calls
        .iter()
        .filter(|c| matches!(c, RecordedCall::InsertChild { .. }))
        .collect();
    assert!(inserts.len() >= 4, "All 4 items must be inserted: {calls:?}");
}

#[test]
fn cx_show_remove_uses_correct_child_view_id() {
    let (cx, backend) = mock_cx();
    let visible = cx.signal(true);
    let _node = cx.show(move || visible.get(), |cx| cx.text("target"));

    // Capture the text view's ID from initial creation
    let initial_calls = backend.calls();
    let text_view_id = initial_calls.iter().find_map(|c| match c {
        RecordedCall::CreateView { id, tag } if tag == "text" => Some(*id),
        _ => None,
    }).expect("Should create a text view");

    backend.clear();
    visible.set(false);

    let remove_calls = backend.calls();
    let removed_id = remove_calls.iter().find_map(|c| match c {
        RecordedCall::RemoveView { id } => Some(*id),
        _ => None,
    }).expect("Should remove a view");

    assert_eq!(removed_id, text_view_id, "Should remove the child text view, not the container");
}

#[test]
fn for_each_disposed_scope_stops_effects() {
    let (cx, backend) = mock_cx();
    let items = cx.signal(vec![1u32, 2]);
    let shared_sig = cx.signal(0i32);

    let sig = shared_sig;
    let _node = cx.for_each(move || items.get(), |i| *i, move |cx, _i| {
        let s = sig;
        cx.effect(move || { let _ = s.get(); });
        cx.text("item")
    });

    backend.clear();
    // Remove item 1 — its scope should be disposed, its effect should stop
    items.set(vec![2]);

    backend.clear();
    shared_sig.set(42);

    // Only item 2's effect should fire, not item 1's (disposed)
    let calls = backend.calls();
    // Should not see any create/remove — just the surviving effect's set_prop calls
    let removes: Vec<_> = calls.iter().filter(|c| matches!(c, RecordedCall::RemoveView { .. })).collect();
    assert_eq!(removes.len(), 0, "Disposed effect should not trigger view removal");
}

#[test]
fn cx_icon_creates_view_and_sets_symbol() {
    let (cx, backend) = mock_cx();
    let node = cx.icon("star.fill");

    assert_eq!(node.tag, "icon");
    assert!(node.text_content.is_none());
    assert!(node.children.is_empty());

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::CreateView { tag, .. } if tag == "icon"
    )));
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "symbol_name" && value == "star.fill"
    )));
}

#[test]
fn cx_checkbox_creates_view_and_sets_props() {
    let (cx, backend) = mock_cx();
    let checked = cx.signal(false);
    let node = cx.checkbox("Accept", checked);

    assert_eq!(node.tag, "checkbox");

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::CreateView { tag, .. } if tag == "checkbox"
    )));
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "title" && value == "Accept"
    )));
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "checked" && value == "false"
    )));
}

#[test]
fn cx_checkbox_click_toggles_signal() {
    Runtime::reset();
    let backend = Rc::new(ironwood_backend_mock::MockBackend::new());
    let b = backend.clone();

    fn checkbox_app(cx: &Cx) -> ironwood_runtime::view_node::ViewNode {
        let checked = cx.signal(false);
        let label = cx.memo(move || format!("checked:{}", checked.get()));
        cx.v_stack(vec![
            cx.text(label),
            cx.checkbox("Accept", checked),
        ])
    }

    let app = ironwood_runtime::app::App::from_rc(backend).mount(checkbox_app);

    let calls = b.calls();
    let checkbox_id = calls.iter().find_map(|c| {
        if let RecordedCall::CreateView { id, tag } = c {
            if tag == "checkbox" { return Some(id.0); }
        }
        None
    }).expect("Checkbox should be created");

    b.clear();
    b.fire_event(&format!(r#"{{"view_id":{},"type":"click"}}"#, checkbox_id));

    let calls = b.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "checked" && value == "true"
    )), "Clicking checkbox should toggle checked to true");
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "text" && value == "checked:true"
    )), "Label should reflect toggled state");

    drop(app);
}

#[test]
fn cx_toggle_creates_view_and_sets_props() {
    let (cx, backend) = mock_cx();
    let on = cx.signal(true);
    let node = cx.toggle("Dark Mode", on);

    assert_eq!(node.tag, "toggle");

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::CreateView { tag, .. } if tag == "toggle"
    )));
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "title" && value == "Dark Mode"
    )));
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "checked" && value == "true"
    )));
}

#[test]
fn cx_toggle_click_toggles_signal() {
    Runtime::reset();
    let backend = Rc::new(ironwood_backend_mock::MockBackend::new());
    let b = backend.clone();

    fn toggle_app(cx: &Cx) -> ironwood_runtime::view_node::ViewNode {
        let on = cx.signal(true);
        let label = cx.memo(move || format!("on:{}", on.get()));
        cx.v_stack(vec![
            cx.text(label),
            cx.toggle("Dark Mode", on),
        ])
    }

    let app = ironwood_runtime::app::App::from_rc(backend).mount(toggle_app);

    let calls = b.calls();
    let toggle_id = calls.iter().find_map(|c| {
        if let RecordedCall::CreateView { id, tag } = c {
            if tag == "toggle" { return Some(id.0); }
        }
        None
    }).expect("Toggle should be created");

    b.clear();
    b.fire_event(&format!(r#"{{"view_id":{},"type":"click"}}"#, toggle_id));

    let calls = b.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "checked" && value == "false"
    )), "Clicking toggle should set checked to false");
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "text" && value == "on:false"
    )), "Label should reflect toggled state");

    drop(app);
}

#[test]
fn cx_image_creates_view_and_sets_source() {
    let (cx, backend) = mock_cx();
    let node = cx.image("star.fill");

    assert_eq!(node.tag, "image");
    assert!(node.children.is_empty());
    assert!(node.text_content.is_none());

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::CreateView { tag, .. } if tag == "image"
    )));
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "source" && value == "star.fill"
    )));
}

#[test]
fn cx_progress_determinate_sets_value() {
    let (cx, backend) = mock_cx();
    let node = cx.progress(0.75);

    assert_eq!(node.tag, "progress");

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::CreateView { tag, .. } if tag == "progress"
    )));
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "value" && value == "0.75"
    )));
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "indeterminate" && value == "false"
    )));
}

#[test]
fn cx_progress_indeterminate() {
    let (cx, backend) = mock_cx();
    let node = cx.progress(ProgressValue::Indeterminate);

    assert_eq!(node.tag, "progress");

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::CreateView { tag, .. } if tag == "progress"
    )));
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "indeterminate" && value == "true"
    )));
    // Should NOT have a "value" prop set
    assert!(!calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, .. } if key == "value"
    )));
}

#[test]
fn cx_slider_creates_view_and_sets_props() {
    let (cx, backend) = mock_cx();
    let value = cx.signal(50.0f64);
    let node = cx.slider(value, 0.0, 100.0);

    assert_eq!(node.tag, "slider");

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::CreateView { tag, .. } if tag == "slider"
    )));
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "min" && value == "0"
    )));
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "max" && value == "100"
    )));
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "value" && value == "50"
    )));
}

#[test]
fn cx_slider_syncs_signal_to_backend() {
    let (cx, backend) = mock_cx();
    let value = cx.signal(10.0f64);
    let _node = cx.slider(value, 0.0, 100.0);

    backend.clear();
    value.set(75.0);

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "value" && value == "75"
    )), "Slider should update backend when signal changes");
}

#[test]
fn cx_dropdown_creates_view_and_sets_props() {
    let (cx, backend) = mock_cx();
    let selected = cx.signal(1usize);
    let node = cx.dropdown(&["Red", "Green", "Blue"], selected);

    assert_eq!(node.tag, "dropdown");

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::CreateView { tag, .. } if tag == "dropdown"
    )));
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "options" && value == "Red\x1FGreen\x1FBlue"
    )));
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "selected" && value == "1"
    )));
}

#[test]
fn cx_dropdown_syncs_signal_to_backend() {
    let (cx, backend) = mock_cx();
    let selected = cx.signal(0usize);
    let _node = cx.dropdown(&["A", "B", "C"], selected);

    backend.clear();
    selected.set(2);

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "selected" && value == "2"
    )), "Dropdown should update backend when signal changes");
}

#[test]
fn cx_list_creates_scroll_and_items() {
    let (cx, backend) = mock_cx();
    let items = cx.signal(vec!["Alpha".to_string(), "Beta".to_string()]);
    let selected = Rc::new(Cell::new(String::new()));

    let sel = selected.clone();
    let _node = cx.list(
        move || items.get(),
        |s| s.clone(),
        |cx, s| cx.text(s.as_str()),
        move |k: String| sel.set(k),
    );

    let calls = backend.calls();
    // Should have a scroll view
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::CreateView { tag, .. } if tag == "scroll"
    )));
    // Should have text views for each item
    let text_creates: Vec<_> = calls.iter().filter(|c| matches!(c,
        RecordedCall::CreateView { tag, .. } if tag == "text"
    )).collect();
    assert_eq!(text_creates.len(), 2, "Should create 2 text views for list items");
}

#[test]
fn cx_context_menu_returns_child() {
    let (cx, _backend) = mock_cx();
    let child = cx.text("hello");
    let child_id = child.id;
    let node = cx.context_menu(child, &[]);
    assert_eq!(node.id, child_id, "context_menu stub should return the child unchanged");
}

#[test]
fn cx_slider_value_change_event_updates_signal() {
    Runtime::reset();
    let backend = Rc::new(ironwood_backend_mock::MockBackend::new());
    let b = backend.clone();

    fn slider_app(cx: &Cx) -> ironwood_runtime::view_node::ViewNode {
        let value = cx.signal(50.0f64);
        let label = cx.memo(move || format!("v:{:.1}", value.get()));
        cx.v_stack(vec![
            cx.text(label),
            cx.slider(value, 0.0, 100.0),
        ])
    }

    let app = ironwood_runtime::app::App::from_rc(backend).mount(slider_app);

    let calls = b.calls();
    let slider_id = calls.iter().find_map(|c| {
        if let RecordedCall::CreateView { id, tag } = c {
            if tag == "slider" { return Some(id.0); }
        }
        None
    }).expect("Slider should be created");

    b.clear();
    b.fire_event(&format!(r#"{{"view_id":{},"type":"value_change","text":"75.0"}}"#, slider_id));

    let calls = b.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "value" && value == "75"
    )), "Signal should update to 75.0 and sync to backend");
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "text" && value == "v:75.0"
    )), "Label should reflect new slider value");

    drop(app);
}

#[test]
fn cx_dropdown_value_change_event_updates_signal() {
    Runtime::reset();
    let backend = Rc::new(ironwood_backend_mock::MockBackend::new());
    let b = backend.clone();

    fn dropdown_app(cx: &Cx) -> ironwood_runtime::view_node::ViewNode {
        let selected = cx.signal(0usize);
        let label = cx.memo(move || format!("sel:{}", selected.get()));
        cx.v_stack(vec![
            cx.text(label),
            cx.dropdown(&["A", "B", "C"], selected),
        ])
    }

    let app = ironwood_runtime::app::App::from_rc(backend).mount(dropdown_app);

    let calls = b.calls();
    let dropdown_id = calls.iter().find_map(|c| {
        if let RecordedCall::CreateView { id, tag } = c {
            if tag == "dropdown" { return Some(id.0); }
        }
        None
    }).expect("Dropdown should be created");

    b.clear();
    b.fire_event(&format!(r#"{{"view_id":{},"type":"value_change","text":"2"}}"#, dropdown_id));

    let calls = b.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "selected" && value == "2"
    )), "Signal should update to index 2 and sync to backend");
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "text" && value == "sel:2"
    )), "Label should reflect new dropdown selection");

    drop(app);
}

#[test]
fn cx_on_key_registers_handler() {
    let (cx, _backend) = mock_cx();
    let called = Rc::new(Cell::new(false));
    let c = called.clone();
    cx.on_key("cmd+s", move || c.set(true));

    // Verify the handler is registered and callable
    let handler = cx.key_handlers().borrow().get("cmd+s").cloned();
    assert!(handler.is_some(), "Key handler should be registered");
    handler.unwrap()();
    assert!(called.get(), "Key handler should have been called");
}

#[test]
fn cx_on_key_handler_cleaned_up_on_scope_drop() {
    Runtime::reset();
    let backend = Rc::new(ironwood_backend_mock::MockBackend::new());

    let key_handlers;
    {
        let cx = Cx::new(backend.clone(), ViewId::ROOT);
        cx.on_key("ctrl+n", || {});
        key_handlers = cx.key_handlers().clone();
        assert!(key_handlers.borrow().contains_key("ctrl+n"));
    } // cx dropped -> scope disposed -> cleanup runs

    assert!(
        !key_handlers.borrow().contains_key("ctrl+n"),
        "Key handler should be removed on scope drop"
    );
}

#[test]
fn cx_focus_traversal_tab() {
    Runtime::reset();
    let backend = Rc::new(ironwood_backend_mock::MockBackend::new());
    let b = backend.clone();

    fn focusable_app(cx: &Cx) -> ironwood_runtime::view_node::ViewNode {
        let value = cx.signal("".to_string());
        cx.v_stack(vec![
            cx.button("Btn", || {}),
            cx.text_field(value, "input"),
        ])
    }

    let app = ironwood_runtime::app::App::from_rc(backend).mount(focusable_app);

    // Find the button and textfield view IDs
    let calls = b.calls();
    let button_id = calls.iter().find_map(|c| {
        if let RecordedCall::CreateView { id, tag } = c {
            if tag == "button" { return Some(*id); }
        }
        None
    }).expect("Button should be created");

    let textfield_id = calls.iter().find_map(|c| {
        if let RecordedCall::CreateView { id, tag } = c {
            if tag == "textfield" { return Some(*id); }
        }
        None
    }).expect("Textfield should be created");

    // Fire Tab key event — should focus the first focusable view (button)
    b.clear();
    b.fire_event(r#"{"view_id":0,"type":"key_down","key":"Tab","modifiers":""}"#);

    let calls = b.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::MakeFirstResponder { id } if *id == button_id
    )), "Tab should focus the first focusable view (button): {calls:?}");

    // Fire Tab again — should focus textfield
    b.clear();
    b.fire_event(r#"{"view_id":0,"type":"key_down","key":"Tab","modifiers":""}"#);

    let calls = b.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::MakeFirstResponder { id } if *id == textfield_id
    )), "Second Tab should focus the textfield: {calls:?}");

    // Fire Tab again — should wrap back to button
    b.clear();
    b.fire_event(r#"{"view_id":0,"type":"key_down","key":"Tab","modifiers":""}"#);

    let calls = b.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::MakeFirstResponder { id } if *id == button_id
    )), "Third Tab should wrap back to button: {calls:?}");

    drop(app);
}

#[test]
fn cx_focus_traversal_shift_tab() {
    Runtime::reset();
    let backend = Rc::new(ironwood_backend_mock::MockBackend::new());
    let b = backend.clone();

    fn focusable_app(cx: &Cx) -> ironwood_runtime::view_node::ViewNode {
        let value = cx.signal("".to_string());
        cx.v_stack(vec![
            cx.button("Btn", || {}),
            cx.text_field(value, "input"),
        ])
    }

    let app = ironwood_runtime::app::App::from_rc(backend).mount(focusable_app);

    let calls = b.calls();
    let button_id = calls.iter().find_map(|c| {
        if let RecordedCall::CreateView { id, tag } = c {
            if tag == "button" { return Some(*id); }
        }
        None
    }).expect("Button should be created");

    let textfield_id = calls.iter().find_map(|c| {
        if let RecordedCall::CreateView { id, tag } = c {
            if tag == "textfield" { return Some(*id); }
        }
        None
    }).expect("Textfield should be created");

    // Fire Shift+Tab — should focus the last focusable view (textfield)
    b.clear();
    b.fire_event(r#"{"view_id":0,"type":"key_down","key":"Tab","modifiers":"shift"}"#);

    let calls = b.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::MakeFirstResponder { id } if *id == textfield_id
    )), "Shift+Tab should focus the last focusable view (textfield): {calls:?}");

    // Fire Shift+Tab again — should go to button
    b.clear();
    b.fire_event(r#"{"view_id":0,"type":"key_down","key":"Tab","modifiers":"shift"}"#);

    let calls = b.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::MakeFirstResponder { id } if *id == button_id
    )), "Second Shift+Tab should focus button: {calls:?}");

    drop(app);
}

#[test]
fn cx_key_down_dispatches_registered_handler() {
    Runtime::reset();
    let backend = Rc::new(ironwood_backend_mock::MockBackend::new());
    let b = backend.clone();

    fn key_app(cx: &Cx) -> ironwood_runtime::view_node::ViewNode {
        let saved = cx.signal(false);
        cx.on_key("cmd+s", move || saved.set(true));
        let label = cx.memo(move || format!("saved:{}", saved.get()));
        cx.text(label)
    }

    let app = ironwood_runtime::app::App::from_rc(backend).mount(key_app);

    b.clear();
    b.fire_event(r#"{"view_id":0,"type":"key_down","key":"s","modifiers":"cmd"}"#);

    let calls = b.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "text" && value == "saved:true"
    )), "cmd+s handler should fire and update label: {calls:?}");

    drop(app);
}

#[test]
fn cx_focusable_views_registered_for_all_widget_types() {
    let (cx, _backend) = mock_cx();
    let checked = cx.signal(false);
    let on = cx.signal(true);
    let text_val = cx.signal("".to_string());
    let area_val = cx.signal("".to_string());
    let slider_val = cx.signal(0.0f64);
    let dropdown_sel = cx.signal(0usize);

    let _b = cx.button("b", || {});
    let _c = cx.checkbox("c", checked);
    let _t = cx.toggle("t", on);
    let _tf = cx.text_field(text_val, "ph");
    let _ta = cx.text_area(area_val, "ph");
    let _s = cx.slider(slider_val, 0.0, 1.0);
    let _d = cx.dropdown(&["a"], dropdown_sel);

    let count = cx.focusable_count();
    assert_eq!(count, 7, "All 7 focusable widget types should register");
}

#[test]
fn cx_segmented_control_creates_view_and_sets_props() {
    let (cx, backend) = mock_cx();
    let selected = cx.signal(1usize);
    let node = cx.segmented_control(&["One", "Two", "Three"], selected);

    assert_eq!(node.tag, "segmented");

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::CreateView { tag, .. } if tag == "segmented"
    )));
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "options" && value == "One\x1FTwo\x1FThree"
    )));
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "selected" && value == "1"
    )));
}

#[test]
fn cx_segmented_control_syncs_signal_to_backend() {
    let (cx, backend) = mock_cx();
    let selected = cx.signal(0usize);
    let _node = cx.segmented_control(&["A", "B"], selected);

    backend.clear();
    selected.set(1);

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "selected" && value == "1"
    )), "Segmented control should update backend when signal changes");
}

#[test]
fn cx_segmented_control_value_change_event_updates_signal() {
    Runtime::reset();
    let backend = Rc::new(ironwood_backend_mock::MockBackend::new());
    let b = backend.clone();

    fn seg_app(cx: &Cx) -> ironwood_runtime::view_node::ViewNode {
        let selected = cx.signal(0usize);
        let label = cx.memo(move || format!("sel:{}", selected.get()));
        cx.v_stack(vec![
            cx.text(label),
            cx.segmented_control(&["A", "B", "C"], selected),
        ])
    }

    let app = ironwood_runtime::app::App::from_rc(backend).mount(seg_app);

    let calls = b.calls();
    let seg_id = calls.iter().find_map(|c| {
        if let RecordedCall::CreateView { id, tag } = c {
            if tag == "segmented" { return Some(id.0); }
        }
        None
    }).expect("Segmented control should be created");

    b.clear();
    b.fire_event(&format!(r#"{{"view_id":{},"type":"value_change","text":"2"}}"#, seg_id));

    let calls = b.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "selected" && value == "2"
    )), "Signal should update to index 2 and sync to backend");
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "text" && value == "sel:2"
    )), "Label should reflect new segmented selection");

    drop(app);
}

#[test]
fn cx_stepper_creates_view_and_sets_props() {
    let (cx, backend) = mock_cx();
    let value = cx.signal(5.0f64);
    let node = cx.stepper(value, 0.0, 10.0, 1.0);

    assert_eq!(node.tag, "stepper");

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::CreateView { tag, .. } if tag == "stepper"
    )));
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "value" && value == "5"
    )));
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "min" && value == "0"
    )));
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "max" && value == "10"
    )));
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "step" && value == "1"
    )));
}

#[test]
fn cx_stepper_syncs_signal_to_backend() {
    let (cx, backend) = mock_cx();
    let value = cx.signal(3.0f64);
    let _node = cx.stepper(value, 0.0, 10.0, 1.0);

    backend.clear();
    value.set(7.0);

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "value" && value == "7"
    )), "Stepper should update backend when signal changes");
}

#[test]
fn cx_stepper_value_change_event_updates_signal() {
    Runtime::reset();
    let backend = Rc::new(ironwood_backend_mock::MockBackend::new());
    let b = backend.clone();

    fn stepper_app(cx: &Cx) -> ironwood_runtime::view_node::ViewNode {
        let value = cx.signal(0.0f64);
        let label = cx.memo(move || format!("v:{}", value.get()));
        cx.v_stack(vec![
            cx.text(label),
            cx.stepper(value, 0.0, 10.0, 1.0),
        ])
    }

    let app = ironwood_runtime::app::App::from_rc(backend).mount(stepper_app);

    let calls = b.calls();
    let stepper_id = calls.iter().find_map(|c| {
        if let RecordedCall::CreateView { id, tag } = c {
            if tag == "stepper" { return Some(id.0); }
        }
        None
    }).expect("Stepper should be created");

    b.clear();
    b.fire_event(&format!(r#"{{"view_id":{},"type":"value_change","text":"3"}}"#, stepper_id));

    let calls = b.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "value" && value == "3"
    )), "Signal should update to 3 and sync to backend");
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "text" && value == "v:3"
    )), "Label should reflect new stepper value");

    drop(app);
}

#[test]
fn cx_radio_group_creates_items() {
    let (cx, backend) = mock_cx();
    let selected = cx.signal(0usize);
    let node = cx.radio_group(&["Red", "Green", "Blue"], selected);

    assert_eq!(node.tag, "v_stack");
    assert_eq!(node.children.len(), 3);

    let calls = backend.calls();
    let text_creates: Vec<_> = calls.iter().filter(|c| matches!(c,
        RecordedCall::CreateView { tag, .. } if tag == "text"
    )).collect();
    assert_eq!(text_creates.len(), 3, "Should create 3 text views for radio options");
}

#[test]
fn cx_radio_group_click_updates_selection() {
    Runtime::reset();
    let backend = Rc::new(ironwood_backend_mock::MockBackend::new());
    let b = backend.clone();

    fn radio_app(cx: &Cx) -> ironwood_runtime::view_node::ViewNode {
        let selected = cx.signal(0usize);
        let label = cx.memo(move || format!("sel:{}", selected.get()));
        cx.v_stack(vec![
            cx.text(label),
            cx.radio_group(&["A", "B", "C"], selected),
        ])
    }

    let app = ironwood_runtime::app::App::from_rc(backend).mount(radio_app);

    // Find a clickable "view" (radio row) that is not the outer v_stacks
    // The radio group creates: v_stack > [view(text), view(text), view(text)]
    // We need the view IDs that have click handlers, so find text "B" and its parent view
    let calls = b.calls();
    // Find all "view" creates (these are the radio row wrappers)
    let view_creates: Vec<_> = calls.iter().filter_map(|c| {
        if let RecordedCall::CreateView { id, tag } = c {
            if tag == "view" { return Some(id.0); }
        }
        None
    }).collect();

    // Try clicking the second radio option (index 1) — click on a view that has a handler
    // We can find it by looking for the view right after the text "B" was set
    // Simpler: just click each view until we get sel:1
    let mut found = false;
    for vid in &view_creates {
        b.clear();
        b.fire_event(&format!(r#"{{"view_id":{},"type":"click"}}"#, vid));
        let calls = b.calls();
        if calls.iter().any(|c| matches!(c,
            RecordedCall::SetProp { key, value, .. } if key == "text" && value == "sel:1"
        )) {
            found = true;
            break;
        }
    }
    assert!(found, "Clicking a radio option should update selection signal");

    drop(app);
}

#[test]
fn cx_search_field_creates_view_and_sets_props() {
    let (cx, backend) = mock_cx();
    let value = cx.signal("query".to_string());
    let node = cx.search_field(value, "Search...");

    assert_eq!(node.tag, "searchfield");

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::CreateView { tag, .. } if tag == "searchfield"
    )));
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "placeholder" && value == "Search..."
    )));
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "text" && value == "query"
    )));
}

#[test]
fn cx_search_field_syncs_signal_to_backend() {
    let (cx, backend) = mock_cx();
    let value = cx.signal("initial".to_string());
    let _node = cx.search_field(value, "Search...");

    backend.clear();
    value.set("updated".to_string());

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "text" && value == "updated"
    )), "Search field should update backend when signal changes");
}

#[test]
fn cx_tab_view_creates_tabs_and_content() {
    let (cx, backend) = mock_cx();
    let tabs: Vec<(&str, Box<dyn Fn(&Cx) -> ironwood_runtime::view_node::ViewNode>)> = vec![
        ("Tab 1", Box::new(|cx| cx.text("Content 1"))),
        ("Tab 2", Box::new(|cx| cx.text("Content 2"))),
    ];
    let node = cx.tab_view(tabs);

    // The tab_view returns a v_stack containing tab_bar (h_stack) and content (v_stack)
    assert_eq!(node.tag, "v_stack");

    let calls = backend.calls();
    // Should have at least the tab label texts
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "text" && value == "Tab 1"
    )));
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "text" && value == "Tab 2"
    )));
    // First tab's content should be visible by default
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "text" && value == "Content 1"
    )));
}

#[test]
fn cx_date_picker_creates_view_and_sets_props() {
    let (cx, backend) = mock_cx();
    let value = cx.signal("2024-01-15".to_string());
    let node = cx.date_picker(value, DatePickerMode::Date);

    assert_eq!(node.tag, "datepicker");

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::CreateView { tag, .. } if tag == "datepicker"
    )));
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "mode" && value == "date"
    )));
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "text" && value == "2024-01-15"
    )));
}

#[test]
fn cx_date_picker_modes() {
    let (cx, backend) = mock_cx();
    let v1 = cx.signal(String::new());
    let _d1 = cx.date_picker(v1, DatePickerMode::Time);

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "mode" && value == "time"
    )));

    backend.clear();
    let v2 = cx.signal(String::new());
    let _d2 = cx.date_picker(v2, DatePickerMode::DateTime);

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "mode" && value == "datetime"
    )));
}

#[test]
fn cx_date_picker_syncs_signal_to_backend() {
    let (cx, backend) = mock_cx();
    let value = cx.signal("2024-01-01".to_string());
    let _node = cx.date_picker(value, DatePickerMode::Date);

    backend.clear();
    value.set("2024-12-31".to_string());

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "text" && value == "2024-12-31"
    )), "Date picker should update backend when signal changes");
}

#[test]
fn cx_toolbar_wraps_items_in_styled_h_stack() {
    let (cx, backend) = mock_cx();
    let node = cx.toolbar(vec![
        cx.button("Save", || {}),
        cx.spacer(),
        cx.button("Settings", || {}),
    ]);

    assert_eq!(node.tag, "h_stack");
    assert_eq!(node.children.len(), 3);
    assert_eq!(node.style.height, ironwood_layout::val::Val::Px(38.0));
    assert_eq!(node.style.border_width, 1.0);

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::CreateView { tag, .. } if tag == "h_stack"
    )));
}

#[test]
fn cx_table_stub_returns_text() {
    let (cx, backend) = mock_cx();
    let node = cx.table(&["Name", "Age"]);

    assert_eq!(node.tag, "text");
    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "text" && value == "TODO: table"
    )));
}

#[test]
fn cx_outline_stub_returns_text() {
    let (cx, backend) = mock_cx();
    let node = cx.outline();

    assert_eq!(node.tag, "text");
    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "text" && value == "TODO: outline"
    )));
}

#[test]
fn cx_focusable_views_registered_for_new_widgets() {
    let (cx, _backend) = mock_cx();
    let seg_sel = cx.signal(0usize);
    let step_val = cx.signal(0.0f64);
    let search_val = cx.signal(String::new());
    let date_val = cx.signal(String::new());

    let _seg = cx.segmented_control(&["A", "B"], seg_sel);
    let _step = cx.stepper(step_val, 0.0, 10.0, 1.0);
    let _search = cx.search_field(search_val, "Search");
    let _date = cx.date_picker(date_val, DatePickerMode::Date);

    let count = cx.focusable_count();
    assert_eq!(count, 4, "All 4 new focusable widget types should register");
}

// ── M11: P2 Widgets ──

#[test]
fn cx_with_tooltip_sets_prop() {
    let (cx, backend) = mock_cx();
    let btn = cx.button("Hover me", || {});
    let node = cx.with_tooltip(btn, "This is a tooltip");

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "tooltip" && value == "This is a tooltip"
    )));
    assert_eq!(node.tag, "button");
}

#[test]
fn cx_with_badge_creates_wrapper_with_badge_text() {
    let (cx, backend) = mock_cx();
    let count = cx.signal(5u32);
    let btn = cx.button("Inbox", || {});
    let node = cx.with_badge(btn, count);

    assert_eq!(node.tag, "view");
    assert_eq!(node.children.len(), 2);
    assert_eq!(node.children[0].tag, "button");
    assert_eq!(node.children[1].tag, "text");

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "text" && value == "5"
    )));
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, .. } if key == "badge"
    )));
}

#[test]
fn cx_with_badge_updates_reactively() {
    let (cx, backend) = mock_cx();
    let count = cx.signal(3u32);
    let btn = cx.button("Mail", || {});
    let _node = cx.with_badge(btn, count);

    count.set(10);
    // effects run synchronously on set()

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "text" && value == "10"
    )));
}

#[test]
fn cx_disclosure_group_toggles_content() {
    let (cx, backend) = mock_cx();
    let expanded = cx.signal(false);
    let _node = cx.disclosure_group("Advanced", expanded, |cx| cx.text("Hidden content"));

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "title" && value.contains("Advanced")
    )));
    assert!(!calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "text" && value == "Hidden content"
    )), "Content should be hidden initially");

    expanded.set(true);
    // effects run synchronously on set()

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "text" && value == "Hidden content"
    )), "Content should appear after expanding");
}

#[test]
fn cx_split_view_creates_two_panes() {
    let (cx, backend) = mock_cx();
    let left = cx.text("Left pane");
    let right = cx.text("Right pane");
    let node = cx.split_view(left, right);

    assert_eq!(node.tag, "splitview");
    assert_eq!(node.children.len(), 2);

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::CreateView { tag, .. } if tag == "splitview"
    )));
    assert!(calls.iter().filter(|c| matches!(c,
        RecordedCall::InsertChild { parent, .. } if *parent == node.id
    )).count() == 2);
}

#[test]
fn cx_popover_shows_content_conditionally() {
    let (cx, backend) = mock_cx();
    let visible = cx.signal(false);
    let anchor = cx.button("Show", || {});
    let _node = cx.popover(anchor, visible, |cx| cx.text("Popover content"));

    let calls = backend.calls();
    assert!(!calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "text" && value == "Popover content"
    )), "Popover content should be hidden initially");

    visible.set(true);
    // effects run synchronously on set()

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "text" && value == "Popover content"
    )), "Popover content should appear when visible");
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::CreateView { tag, .. } if tag == "popover"
    )));
}

#[test]
fn cx_color_picker_creates_and_syncs() {
    let (cx, backend) = mock_cx();
    let color = cx.signal(0xFF0000FFu32);
    let node = cx.color_picker(color);

    assert_eq!(node.tag, "colorpicker");

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::CreateView { tag, .. } if tag == "colorpicker"
    )));
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, .. } if key == "color"
    )));
}

#[test]
fn cx_color_picker_registers_focusable() {
    let (cx, _backend) = mock_cx();
    let color = cx.signal(0x00FF00FFu32);
    let _node = cx.color_picker(color);

    assert_eq!(cx.focusable_count(), 1);
}

#[test]
fn cx_set_menu_bar_registers_handlers() {
    let (cx, backend) = mock_cx();
    let called = Rc::new(Cell::new(false));
    let called_clone = called.clone();

    cx.set_menu_bar(vec![
        ("File", vec![
            ("New", Rc::new(move || { called_clone.set(true); })),
            ("Open", Rc::new(|| {})),
        ]),
    ]);

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "menu_bar" && value.contains("File")
    )));

    let handlers = cx.key_handlers();
    let handler = handlers.borrow().get("menu:File:New").cloned();
    assert!(handler.is_some(), "Menu handler should be registered");
    handler.unwrap()();
    assert!(called.get(), "Menu handler should have been called");
}

#[test]
fn cx_with_badge_zero_count_shows_empty() {
    let (cx, backend) = mock_cx();
    let count = cx.signal(0u32);
    let btn = cx.button("Inbox", || {});
    let _node = cx.with_badge(btn, count);

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "text" && value.is_empty()
    )), "Badge with count=0 should set empty text");
}

#[test]
fn cx_popover_hides_on_toggle_off() {
    let (cx, backend) = mock_cx();
    let visible = cx.signal(false);
    let anchor = cx.button("Show", || {});
    let _node = cx.popover(anchor, visible, |cx| cx.text("Pop content"));

    visible.set(true);
    // effects run synchronously on set()

    visible.set(false);
    // effects run synchronously on set()

    let calls = backend.calls();
    let remove_count = calls.iter().filter(|c| matches!(c, RecordedCall::RemoveView { .. })).count();
    assert!(remove_count > 0, "Popover content should be removed when hidden");
}

#[test]
fn cx_color_picker_reacts_to_signal_change() {
    let (cx, backend) = mock_cx();
    let color = cx.signal(0xFF0000FFu32);
    let _node = cx.color_picker(color);

    backend.clear();
    color.set(0x00FF00FFu32);

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, .. } if key == "color"
    )), "Color picker should update when signal changes");
}

#[test]
fn cx_set_menu_bar_multiple_menus() {
    let (cx, backend) = mock_cx();
    cx.set_menu_bar(vec![
        ("File", vec![("New", Rc::new(|| {}))]),
        ("Edit", vec![("Copy", Rc::new(|| {})), ("Paste", Rc::new(|| {}))]),
    ]);

    let calls = backend.calls();
    let menu_call = calls.iter().find(|c| matches!(c,
        RecordedCall::SetProp { key, .. } if key == "menu_bar"
    ));
    assert!(menu_call.is_some());

    if let Some(RecordedCall::SetProp { value, .. }) = menu_call {
        assert!(value.contains("File"), "Should contain File menu");
        assert!(value.contains("Edit"), "Should contain Edit menu");
        assert!(value.contains("Copy"), "Should contain Copy item");
        assert!(value.contains("Paste"), "Should contain Paste item");
    }

    let handlers = cx.key_handlers();
    let h = handlers.borrow();
    assert!(h.contains_key("menu:File:New"));
    assert!(h.contains_key("menu:Edit:Copy"));
    assert!(h.contains_key("menu:Edit:Paste"));
}

#[test]
fn cx_with_tooltip_empty_noop() {
    let (cx, backend) = mock_cx();
    let btn = cx.button("Test", || {});
    let _node = cx.with_tooltip(btn, "");

    let calls = backend.calls();
    assert!(!calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, .. } if key == "tooltip"
    )), "Empty tooltip should not set prop");
}

// ── M12: Animation System ──

#[test]
fn cx_animate_calls_backend_animate_prop() {
    use ironwood_layout::animation::{Animation, AnimProperty, Easing};

    let (cx, backend) = mock_cx();
    let node = cx.text("Fade me");

    let anim = Animation::new(AnimProperty::Opacity, 300)
        .easing(Easing::EaseOut);
    cx.animate(node.id, &anim, ironwood_runtime::backend::PropValue::F64(0.0));

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::AnimateProp { key, duration_ms, easing, .. }
        if key == "opacity" && *duration_ms == 300 && easing == "easeOut"
    )));
}

#[test]
fn cx_show_animated_fade_in() {
    use ironwood_layout::animation::Transition;

    let (cx, backend) = mock_cx();
    let visible = cx.signal(false);
    let _node = cx.show_animated(move || visible.get(), Transition::Fade, |cx| cx.text("Hello"));

    assert!(!backend.calls().iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "text" && value == "Hello"
    )));

    visible.set(true);

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "text" && value == "Hello"
    )), "Content should appear");
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::AnimateProp { key, .. } if key == "opacity"
    )), "Should animate opacity");
}

#[test]
fn cx_show_animated_fade_out() {
    use ironwood_layout::animation::Transition;

    let (cx, backend) = mock_cx();
    let visible = cx.signal(true);
    let _node = cx.show_animated(move || visible.get(), Transition::Fade, |cx| cx.text("Bye"));

    backend.clear();
    visible.set(false);

    let calls = backend.calls();
    assert!(!calls.iter().any(|c| matches!(c,
        RecordedCall::AnimateProp { key, .. } if key == "opacity"
    )), "Should not animate opacity on hide — view is destroyed synchronously before animation runs");
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::RemoveView { .. }
    )), "Should remove view on hide");
}

// ── Phase 0: RockSolid Retros Framework Features ──

#[test]
fn cx_scroll_horizontal_creates_scroll_with_horizontal_prop() {
    let (cx, backend) = mock_cx();
    let content = cx.text("wide content");
    let node = cx.scroll_horizontal(content);

    assert_eq!(node.tag, "scroll");
    assert_eq!(node.children.len(), 1);

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::CreateView { tag, .. } if tag == "scroll"
    )));
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "horizontal_scroll" && value == "true"
    )), "scroll_horizontal should set horizontal_scroll prop to true");
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::InsertChild { .. }
    )), "scroll_horizontal should insert child");
}

#[test]
fn cx_canvas_creates_canvas_view() {
    let (cx, backend) = mock_cx();
    let content = cx.text("canvas content");
    let node = cx.canvas(content);

    assert_eq!(node.tag, "canvas");
    assert_eq!(node.children.len(), 1);

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::CreateView { tag, .. } if tag == "canvas"
    )));
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::InsertChild { .. }
    )), "canvas should insert child");
}

#[test]
fn cx_canvas_has_flex_grow_style() {
    let (cx, _backend) = mock_cx();
    let content = cx.text("content");
    let node = cx.canvas(content);

    assert_eq!(node.style.flex_grow, 1.0, "canvas should have flex_grow=1.0");
}

#[test]
fn cx_image_from_data_creates_image_view_with_bytes() {
    let (cx, backend) = mock_cx();
    let data = vec![0x89, 0x50, 0x4E, 0x47]; // PNG magic bytes
    let node = cx.image_from_data(&data);

    assert_eq!(node.tag, "image");
    assert!(node.children.is_empty());
    assert!(node.text_content.is_none());

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::CreateView { tag, .. } if tag == "image"
    )));
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "image_data" && value == "<4 bytes>"
    )), "image_from_data should set image_data prop with bytes");
}

#[test]
fn cx_image_from_data_empty_bytes() {
    let (cx, backend) = mock_cx();
    let data: Vec<u8> = vec![];
    let node = cx.image_from_data(&data);

    assert_eq!(node.tag, "image");

    let calls = backend.calls();
    assert!(calls.iter().any(|c| matches!(c,
        RecordedCall::SetProp { key, value, .. } if key == "image_data" && value == "<0 bytes>"
    )), "image_from_data should handle empty byte data");
}

#[test]
fn cx_image_from_data_default_style() {
    let (cx, _backend) = mock_cx();
    let data = vec![0xFF; 100];
    let node = cx.image_from_data(&data);

    assert_eq!(
        node.style.width,
        ironwood_layout::val::Val::Px(24.0),
        "image_from_data should have default 24px width"
    );
    assert_eq!(
        node.style.height,
        ironwood_layout::val::Val::Px(24.0),
        "image_from_data should have default 24px height"
    );
}
