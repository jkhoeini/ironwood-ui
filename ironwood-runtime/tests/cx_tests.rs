use std::cell::Cell;
use std::rc::Rc;

use ironwood_core::runtime::Runtime;
use ironwood_core::signal::Signal;
use ironwood_runtime::cx::Cx;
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
