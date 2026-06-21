use std::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::Hash;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ironwood_core::effect::Effect;
use ironwood_core::list::{diff, DiffOp};
use ironwood_core::memo::Memo;
use ironwood_core::runtime::Runtime;
use ironwood_core::scope::Scope;
use ironwood_core::signal::Signal;

use ironwood_layout::animation::{Animation, Transition};
use ironwood_layout::color::Color;
use ironwood_layout::engine::LayoutEngine;
use ironwood_layout::style::{Align, Style};
use ironwood_layout::val::Val;

use crate::backend::{PlatformBackend, PropValue};
use crate::view_id::ViewId;
use crate::view_node::ViewNode;

pub(crate) type ClickHandlers = Rc<RefCell<HashMap<u64, Rc<dyn Fn()>>>>;
pub(crate) type TextChangeHandlers = Rc<RefCell<HashMap<u64, Signal<String>>>>;
pub(crate) type ValueChangeHandlers = Rc<RefCell<HashMap<u64, Rc<dyn Fn(f64)>>>>;
pub(crate) type SharedLayout = Rc<RefCell<LayoutEngine>>;
pub(crate) type TimerCallbacks = Rc<RefCell<Vec<Box<dyn FnMut()>>>>;
pub(crate) type TimerTicks = Arc<Mutex<Vec<usize>>>;
pub(crate) type ScrollViews = Rc<RefCell<Vec<u64>>>;
pub(crate) type FocusableViews = Rc<RefCell<Vec<u64>>>;
pub(crate) type CurrentFocus = Rc<RefCell<Option<usize>>>;
pub(crate) type KeyHandlers = Rc<RefCell<HashMap<String, Rc<dyn Fn()>>>>;

/// Value for a progress indicator: either a determinate fraction (0.0-1.0) or indeterminate.
#[derive(Debug, Clone, Copy)]
pub enum ProgressValue {
    Determinate(f64),
    Indeterminate,
}

impl From<f64> for ProgressValue {
    fn from(v: f64) -> Self {
        ProgressValue::Determinate(v)
    }
}

/// Mode for a date picker control.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DatePickerMode {
    Date,
    Time,
    DateTime,
}

impl DatePickerMode {
    fn as_str(&self) -> &'static str {
        match self {
            DatePickerMode::Date => "date",
            DatePickerMode::Time => "time",
            DatePickerMode::DateTime => "datetime",
        }
    }
}

pub struct Cx {
    pub(crate) scope: RefCell<Scope>,
    pub(crate) backend: Rc<dyn PlatformBackend>,
    pub(crate) root_id: ViewId,
    pub(crate) click_handlers: ClickHandlers,
    pub(crate) text_change_handlers: TextChangeHandlers,
    pub(crate) value_change_handlers: ValueChangeHandlers,
    pub(crate) layout: Option<SharedLayout>,
    pub(crate) timer_callbacks: TimerCallbacks,
    pub(crate) timer_ticks: TimerTicks,
    pub(crate) scroll_views: ScrollViews,
    pub(crate) focusable_views: FocusableViews,
    pub(crate) current_focus: CurrentFocus,
    pub(crate) key_handlers: KeyHandlers,
}

impl Cx {
    pub fn new(backend: Rc<dyn PlatformBackend>, root_id: ViewId) -> Self {
        Self {
            scope: RefCell::new(Scope::new()),
            backend,
            root_id,
            click_handlers: Rc::new(RefCell::new(HashMap::new())),
            text_change_handlers: Rc::new(RefCell::new(HashMap::new())),
            value_change_handlers: Rc::new(RefCell::new(HashMap::new())),
            layout: None,
            timer_callbacks: Rc::new(RefCell::new(Vec::new())),
            timer_ticks: Arc::new(Mutex::new(Vec::new())),
            scroll_views: Rc::new(RefCell::new(Vec::new())),
            focusable_views: Rc::new(RefCell::new(Vec::new())),
            current_focus: Rc::new(RefCell::new(None)),
            key_handlers: Rc::new(RefCell::new(HashMap::new())),
        }
    }

    pub(crate) fn with_layout(
        backend: Rc<dyn PlatformBackend>,
        root_id: ViewId,
        layout: SharedLayout,
    ) -> Self {
        Self {
            scope: RefCell::new(Scope::new()),
            backend,
            root_id,
            click_handlers: Rc::new(RefCell::new(HashMap::new())),
            text_change_handlers: Rc::new(RefCell::new(HashMap::new())),
            value_change_handlers: Rc::new(RefCell::new(HashMap::new())),
            layout: Some(layout),
            timer_callbacks: Rc::new(RefCell::new(Vec::new())),
            timer_ticks: Arc::new(Mutex::new(Vec::new())),
            scroll_views: Rc::new(RefCell::new(Vec::new())),
            focusable_views: Rc::new(RefCell::new(Vec::new())),
            current_focus: Rc::new(RefCell::new(None)),
            key_handlers: Rc::new(RefCell::new(HashMap::new())),
        }
    }

    fn child(&self) -> Self {
        Self {
            scope: RefCell::new(Scope::new()),
            backend: self.backend.clone(),
            root_id: self.root_id,
            click_handlers: self.click_handlers.clone(),
            text_change_handlers: self.text_change_handlers.clone(),
            value_change_handlers: self.value_change_handlers.clone(),
            layout: self.layout.clone(),
            timer_callbacks: self.timer_callbacks.clone(),
            timer_ticks: self.timer_ticks.clone(),
            scroll_views: self.scroll_views.clone(),
            focusable_views: self.focusable_views.clone(),
            current_focus: self.current_focus.clone(),
            key_handlers: self.key_handlers.clone(),
        }
    }

    pub fn signal<T: Any + Clone + 'static>(&self, initial: T) -> Signal<T> {
        let id = Runtime::with(|rt| rt.create_signal(initial));
        self.scope.borrow_mut().track_signal(id);
        Signal::new(id)
    }

    pub fn memo<T: Any + Clone + 'static>(&self, compute: impl FnMut() -> T + 'static) -> Memo<T> {
        let id = Runtime::with(|rt| rt.create_memo(compute));
        self.scope.borrow_mut().track_memo(id);
        Memo::new(id)
    }

    pub fn effect(&self, callback: impl FnMut() + 'static) -> Effect {
        let id = Runtime::with(|rt| rt.create_effect(callback));
        self.scope.borrow_mut().track_effect(id);
        Effect::new(id)
    }

    pub fn batch(&self, f: impl FnOnce()) {
        Runtime::with(|rt| rt.batch(f));
    }

    pub fn interval(&self, duration: Duration, callback: impl FnMut() + 'static) {
        let id = self.timer_callbacks.borrow().len();
        self.timer_callbacks.borrow_mut().push(Box::new(callback));

        let ticks = self.timer_ticks.clone();
        let wake_fn = self.backend.wake_sender();
        let active = Arc::new(AtomicBool::new(true));
        let active_clone = active.clone();

        std::thread::spawn(move || {
            while active_clone.load(Ordering::Relaxed) {
                std::thread::sleep(duration);
                if !active_clone.load(Ordering::Relaxed) {
                    break;
                }
                ticks.lock().unwrap().push(id);
                if let Some(ref wake) = wake_fn {
                    wake();
                }
            }
        });

        self.scope.borrow_mut().on_cleanup(move || {
            active.store(false, Ordering::Relaxed);
        });
    }

    pub fn text(&self, label: impl Into<TextSource>) -> ViewNode {
        let source = label.into();
        let id = ViewId::next();
        let backend = self.backend.clone();
        let layout = self.layout.clone();

        backend.create_view(id, "text");

        let text_content;

        match source {
            TextSource::Static(s) => {
                text_content = s.clone();
                backend.set_prop(id, "text", PropValue::String(s));
            }
            TextSource::Reactive(mut f) => {
                let b = backend.clone();
                let layout_for_effect = layout.clone();
                let initial = f();
                text_content = initial.clone();
                b.set_prop(id, "text", PropValue::String(initial));
                self.effect(move || {
                    let val = f();
                    b.set_prop(id, "text", PropValue::String(val.clone()));
                    if let Some(ref l) = layout_for_effect {
                        l.borrow_mut().update_text(id.0, val);
                    }
                });
            }
        }

        ViewNode {
            id,
            tag: "text".to_string(),
            children: Vec::new(),
            style: Style::new(),
            text_content: Some(text_content),
        }
    }

    pub fn icon(&self, symbol_name: &str) -> ViewNode {
        let id = ViewId::next();
        let backend = self.backend.clone();

        backend.create_view(id, "icon");
        backend.set_prop(id, "symbol_name", PropValue::String(symbol_name.to_string()));

        ViewNode {
            id,
            tag: "icon".to_string(),
            children: Vec::new(),
            style: Style::new().width(Val::Px(20.0)).height(Val::Px(20.0)),
            text_content: None,
        }
    }

    pub fn button(&self, label: &str, on_click: impl Fn() + 'static) -> ViewNode {
        let id = ViewId::next();
        let backend = self.backend.clone();

        backend.create_view(id, "button");
        backend.set_prop(id, "title", PropValue::String(label.to_string()));
        self.register_focusable(id.0);

        let callback: Rc<dyn Fn()> = Rc::new(on_click);
        self.click_handlers.borrow_mut().insert(id.0, callback);
        let ch = self.click_handlers.clone();
        let view_id = id.0;
        self.scope.borrow_mut().on_cleanup(move || {
            ch.borrow_mut().remove(&view_id);
        });

        ViewNode {
            id,
            tag: "button".to_string(),
            children: Vec::new(),
            style: Style::new().height(Val::Px(24.0)).padding_horizontal(12.0),
            text_content: Some(label.to_string()),
        }
    }

    pub fn icon_button(
        &self,
        symbol_name: &str,
        on_click: impl Fn() + 'static,
    ) -> ViewNode {
        let id = ViewId::next();
        let backend = self.backend.clone();

        backend.create_view(id, "button");
        backend.set_prop(id, "title", PropValue::String(String::new()));
        backend.set_prop(
            id,
            "symbol_name",
            PropValue::String(symbol_name.to_string()),
        );
        self.register_focusable(id.0);

        let callback: Rc<dyn Fn()> = Rc::new(on_click);
        self.click_handlers.borrow_mut().insert(id.0, callback);
        let ch = self.click_handlers.clone();
        let view_id = id.0;
        self.scope.borrow_mut().on_cleanup(move || {
            ch.borrow_mut().remove(&view_id);
        });

        ViewNode {
            id,
            tag: "button".to_string(),
            children: Vec::new(),
            style: Style::new(),
            text_content: None,
        }
    }

    pub fn checkbox(&self, label: &str, checked: Signal<bool>) -> ViewNode {
        let id = ViewId::next();
        let backend = self.backend.clone();

        backend.create_view(id, "checkbox");
        backend.set_prop(id, "title", PropValue::String(label.to_string()));
        backend.set_prop(id, "checked", PropValue::Bool(checked.get()));
        self.register_focusable(id.0);

        let callback: Rc<dyn Fn()> = Rc::new(move || {
            checked.set(!checked.get());
        });
        self.click_handlers.borrow_mut().insert(id.0, callback);
        let ch = self.click_handlers.clone();
        let view_id = id.0;
        self.scope.borrow_mut().on_cleanup(move || {
            ch.borrow_mut().remove(&view_id);
        });

        let b = backend.clone();
        self.effect(move || {
            let val = checked.get();
            b.set_prop(id, "checked", PropValue::Bool(val));
        });

        ViewNode {
            id,
            tag: "checkbox".to_string(),
            children: Vec::new(),
            style: Style::new().height(Val::Px(24.0)),
            text_content: Some(label.to_string()),
        }
    }

    pub fn toggle(&self, label: &str, on: Signal<bool>) -> ViewNode {
        let id = ViewId::next();
        let backend = self.backend.clone();

        backend.create_view(id, "toggle");
        backend.set_prop(id, "title", PropValue::String(label.to_string()));
        backend.set_prop(id, "checked", PropValue::Bool(on.get()));
        self.register_focusable(id.0);

        let callback: Rc<dyn Fn()> = Rc::new(move || {
            on.set(!on.get());
        });
        self.click_handlers.borrow_mut().insert(id.0, callback);
        let ch = self.click_handlers.clone();
        let view_id = id.0;
        self.scope.borrow_mut().on_cleanup(move || {
            ch.borrow_mut().remove(&view_id);
        });

        let b = backend.clone();
        self.effect(move || {
            let val = on.get();
            b.set_prop(id, "checked", PropValue::Bool(val));
        });

        ViewNode {
            id,
            tag: "toggle".to_string(),
            children: Vec::new(),
            style: Style::new().height(Val::Px(24.0)),
            text_content: Some(label.to_string()),
        }
    }

    pub fn image(&self, source: &str) -> ViewNode {
        let id = ViewId::next();
        let backend = self.backend.clone();

        backend.create_view(id, "image");
        backend.set_prop(id, "source", PropValue::String(source.to_string()));

        ViewNode {
            id,
            tag: "image".to_string(),
            children: Vec::new(),
            style: Style::new().width(Val::Px(24.0)).height(Val::Px(24.0)),
            text_content: None,
        }
    }

    pub fn image_from_data(&self, data: &[u8]) -> ViewNode {
        let id = ViewId::next();
        let backend = self.backend.clone();

        backend.create_view(id, "image");
        backend.set_prop(id, "image_data", PropValue::Bytes(data.to_vec()));

        ViewNode {
            id,
            tag: "image".to_string(),
            children: Vec::new(),
            style: Style::new().width(Val::Px(24.0)).height(Val::Px(24.0)),
            text_content: None,
        }
    }

    pub fn progress(&self, value: impl Into<ProgressValue>) -> ViewNode {
        let id = ViewId::next();
        let backend = self.backend.clone();

        backend.create_view(id, "progress");

        match value.into() {
            ProgressValue::Determinate(v) => {
                backend.set_prop(id, "value", PropValue::F64(v));
                backend.set_prop(id, "indeterminate", PropValue::Bool(false));
            }
            ProgressValue::Indeterminate => {
                backend.set_prop(id, "indeterminate", PropValue::Bool(true));
            }
        }

        ViewNode {
            id,
            tag: "progress".to_string(),
            children: Vec::new(),
            style: Style::new().height(Val::Px(4.0)).flex_grow(1.0),
            text_content: None,
        }
    }

    pub fn v_stack(&self, children: Vec<ViewNode>) -> ViewNode {
        self.stack("v_stack", children)
    }

    pub fn h_stack(&self, children: Vec<ViewNode>) -> ViewNode {
        self.stack("h_stack", children)
    }

    pub fn glass_panel(&self, children: Vec<ViewNode>) -> ViewNode {
        self.stack("glass", children)
    }

    fn stack(&self, tag: &str, children: Vec<ViewNode>) -> ViewNode {
        let id = ViewId::next();
        let backend = self.backend.clone();

        backend.create_view(id, tag);

        for (i, child) in children.iter().enumerate() {
            backend.insert_child(id, child.id, i as u32);
        }

        ViewNode {
            id,
            tag: tag.to_string(),
            children,
            style: Style::new().gap(8.0),
            text_content: None,
        }
    }

    pub fn spacer(&self) -> ViewNode {
        let id = ViewId::next();
        self.backend.create_view(id, "spacer");
        ViewNode {
            id,
            tag: "spacer".to_string(),
            children: Vec::new(),
            style: Style::new().flex_grow(1.0),
            text_content: None,
        }
    }

    pub fn divider(&self) -> ViewNode {
        let id = ViewId::next();
        self.backend.create_view(id, "divider");
        ViewNode {
            id,
            tag: "divider".to_string(),
            children: Vec::new(),
            style: Style::new().height(Val::Px(1.0)),
            text_content: None,
        }
    }

    pub fn text_field(&self, value: Signal<String>, placeholder: &str) -> ViewNode {
        let id = ViewId::next();
        let backend = self.backend.clone();
        let layout = self.layout.clone();

        backend.create_view(id, "textfield");
        backend.set_prop(
            id,
            "placeholder",
            PropValue::String(placeholder.to_string()),
        );
        self.register_focusable(id.0);

        let b = backend.clone();
        let initial = value.get();
        let text_content = initial.clone();
        b.set_prop(id, "text", PropValue::String(initial));

        self.text_change_handlers.borrow_mut().insert(id.0, value);
        let th = self.text_change_handlers.clone();
        let view_id = id.0;
        self.scope.borrow_mut().on_cleanup(move || {
            th.borrow_mut().remove(&view_id);
        });

        let layout_for_effect = layout.clone();
        self.effect(move || {
            let val = value.get();
            b.set_prop(id, "text", PropValue::String(val.clone()));
            if let Some(ref l) = layout_for_effect {
                l.borrow_mut().update_text(id.0, val);
            }
        });

        ViewNode {
            id,
            tag: "textfield".to_string(),
            children: Vec::new(),
            style: Style::new().height(Val::Px(24.0)),
            text_content: Some(text_content),
        }
    }

    pub fn text_area(&self, value: Signal<String>, placeholder: &str) -> ViewNode {
        let id = ViewId::next();
        let backend = self.backend.clone();

        backend.create_view(id, "textarea");
        backend.set_prop(id, "placeholder", PropValue::String(placeholder.to_string()));
        self.register_focusable(id.0);

        let b = backend.clone();
        let initial = value.get();
        b.set_prop(id, "text", PropValue::String(initial));

        self.text_change_handlers.borrow_mut().insert(id.0, value);
        let th = self.text_change_handlers.clone();
        let view_id = id.0;
        self.scope.borrow_mut().on_cleanup(move || {
            th.borrow_mut().remove(&view_id);
        });

        self.effect(move || {
            let val = value.get();
            b.set_prop(id, "text", PropValue::String(val.clone()));
        });

        ViewNode {
            id,
            tag: "textarea".to_string(),
            children: Vec::new(),
            style: Style::new().height(Val::Px(120.0)),
            text_content: None,
        }
    }

    pub fn scroll(&self, child: ViewNode) -> ViewNode {
        let id = ViewId::next();
        self.backend.create_view(id, "scroll");
        self.backend.insert_child(id, child.id, 0);
        self.scroll_views.borrow_mut().push(id.0);

        ViewNode {
            id,
            tag: "scroll".to_string(),
            children: vec![child],
            style: Style::new().flex_grow(1.0),
            text_content: None,
        }
    }

    pub fn scroll_horizontal(&self, child: ViewNode) -> ViewNode {
        let id = ViewId::next();
        self.backend.create_view(id, "scroll");
        self.backend
            .set_prop(id, "horizontal_scroll", PropValue::Bool(true));
        self.backend.insert_child(id, child.id, 0);
        self.scroll_views.borrow_mut().push(id.0);

        ViewNode {
            id,
            tag: "scroll".to_string(),
            children: vec![child],
            style: Style::new().flex_grow(1.0),
            text_content: None,
        }
    }

    pub fn canvas(&self, child: ViewNode) -> ViewNode {
        let id = ViewId::next();
        self.backend.create_view(id, "canvas");
        self.backend.insert_child(id, child.id, 0);
        self.scroll_views.borrow_mut().push(id.0);

        ViewNode {
            id,
            tag: "canvas".to_string(),
            children: vec![child],
            style: Style::new().flex_grow(1.0),
            text_content: None,
        }
    }

    pub fn component(&self, builder: impl FnOnce(&Cx) -> ViewNode) -> ViewNode {
        let child_cx = self.child();
        let node = builder(&child_cx);
        let child_scope = child_cx.scope.into_inner();
        self.scope.borrow_mut().add_child(child_scope);
        node
    }

    pub fn show(
        &self,
        condition: impl Fn() -> bool + 'static,
        builder: impl Fn(&Cx) -> ViewNode + 'static,
    ) -> ViewNode {
        let container_id = ViewId::next();
        self.backend.create_view(container_id, "view");
        if let Some(ref l) = self.layout {
            l.borrow_mut().add_container(container_id.0, &Style::new(), true, &[]);
        }

        let backend = self.backend.clone();
        let click_handlers = self.click_handlers.clone();
        let text_change_handlers = self.text_change_handlers.clone();
        let value_change_handlers = self.value_change_handlers.clone();
        let timer_callbacks = self.timer_callbacks.clone();
        let timer_ticks = self.timer_ticks.clone();
        let scroll_views = self.scroll_views.clone();
        let focusable_views = self.focusable_views.clone();
        let current_focus = self.current_focus.clone();
        let key_handlers = self.key_handlers.clone();
        let layout = self.layout.clone();
        let root_id = self.root_id;
        let current_child: Rc<RefCell<Option<(ViewNode, Scope)>>> = Rc::new(RefCell::new(None));
        let current = current_child.clone();

        self.effect(move || {
            let visible = condition();
            let mut current = current.borrow_mut();

            if visible {
                if current.is_none() {
                    let child_cx = Cx {
                        scope: RefCell::new(Scope::new()),
                        backend: backend.clone(),
                        root_id,
                        click_handlers: click_handlers.clone(),
                        text_change_handlers: text_change_handlers.clone(),
                        value_change_handlers: value_change_handlers.clone(),
                        layout: layout.clone(),
                        timer_callbacks: timer_callbacks.clone(),
                        timer_ticks: timer_ticks.clone(),
                        scroll_views: scroll_views.clone(),
                        focusable_views: focusable_views.clone(),
                        current_focus: current_focus.clone(),
                        key_handlers: key_handlers.clone(),
                    };
                    let node = builder(&child_cx);
                    apply_visual_style_recursive(&node, &*backend);
                    if let Some(ref l) = layout {
                        register_node_in_layout(&node, l);
                        l.borrow_mut().insert_child(container_id.0, node.id.0, 0);
                    }
                    backend.insert_child(container_id, node.id, 0);
                    let scope = child_cx.scope.into_inner();
                    *current = Some((node, scope));
                }
            } else if let Some((node, scope)) = current.take() {
                backend.remove_view(node.id);
                if let Some(ref l) = layout {
                    l.borrow_mut().remove(node.id.0);
                }
                drop(scope);
            }
        });

        ViewNode {
            id: container_id,
            tag: "view".to_string(),
            children: Vec::new(),
            style: Style::new(),
            text_content: None,
        }
    }

    pub fn for_each<T, K, KF, BF>(
        &self,
        items: impl Fn() -> Vec<T> + 'static,
        key_fn: KF,
        builder: BF,
    ) -> ViewNode
    where
        T: Clone + 'static,
        K: Hash + Eq + Clone + 'static,
        KF: Fn(&T) -> K + 'static,
        BF: Fn(&Cx, &T) -> ViewNode + 'static,
    {
        let container_id = ViewId::next();
        self.backend.create_view(container_id, "view");
        if let Some(ref l) = self.layout {
            l.borrow_mut().add_container(container_id.0, &Style::new(), true, &[]);
        }

        let backend = self.backend.clone();
        let click_handlers = self.click_handlers.clone();
        let text_change_handlers = self.text_change_handlers.clone();
        let value_change_handlers = self.value_change_handlers.clone();
        let timer_callbacks = self.timer_callbacks.clone();
        let timer_ticks = self.timer_ticks.clone();
        let scroll_views = self.scroll_views.clone();
        let focusable_views = self.focusable_views.clone();
        let current_focus = self.current_focus.clone();
        let key_handlers = self.key_handlers.clone();
        let layout = self.layout.clone();
        let root_id = self.root_id;
        let state: Rc<RefCell<ForEachState<K>>> = Rc::new(RefCell::new(ForEachState {
            keys: Vec::new(),
            entries: HashMap::new(),
        }));

        let st = state.clone();
        self.effect(move || {
            let list = items();
            let new_keys: Vec<K> = list.iter().map(&key_fn).collect();
            let mut st = st.borrow_mut();

            let ops = diff(&st.keys, &new_keys);

            let has_moves = ops.iter().any(|o| matches!(o, DiffOp::Move { .. }));

            for op in &ops {
                if let DiffOp::Remove { key } = op
                    && let Some(entry) = st.entries.remove(key) {
                        backend.remove_view(entry.node_id);
                        if let Some(ref l) = layout {
                            l.borrow_mut().remove(entry.node_id.0);
                        }
                        drop(entry.scope);
                    }
            }

            for op in &ops {
                if let DiffOp::Insert { index, key } = op {
                    let item = &list[*index];
                    let child_cx = Cx {
                        scope: RefCell::new(Scope::new()),
                        backend: backend.clone(),
                        root_id,
                        click_handlers: click_handlers.clone(),
                        text_change_handlers: text_change_handlers.clone(),
                        value_change_handlers: value_change_handlers.clone(),
                        layout: layout.clone(),
                        timer_callbacks: timer_callbacks.clone(),
                        timer_ticks: timer_ticks.clone(),
                        scroll_views: scroll_views.clone(),
                        focusable_views: focusable_views.clone(),
                        current_focus: current_focus.clone(),
                        key_handlers: key_handlers.clone(),
                    };
                    let node = builder(&child_cx, item);
                    apply_visual_style_recursive(&node, &*backend);
                    if let Some(ref l) = layout {
                        register_node_in_layout(&node, l);
                    }
                    let scope = child_cx.scope.into_inner();
                    if !has_moves {
                        backend.insert_child(container_id, node.id, *index as u32);
                        if let Some(ref l) = layout {
                            l.borrow_mut().insert_child(container_id.0, node.id.0, *index);
                        }
                    }
                    st.entries.insert(key.clone(), ForEachEntry {
                        node_id: node.id,
                        scope,
                    });
                }
            }

            if has_moves {
                for key in st.keys.iter() {
                    if let Some(entry) = st.entries.get(key) {
                        backend.remove_child(container_id, entry.node_id);
                    }
                }
                let child_ids: Vec<u64> = new_keys
                    .iter()
                    .filter_map(|k| st.entries.get(k).map(|e| e.node_id.0))
                    .collect();
                if let Some(ref l) = layout {
                    l.borrow_mut().set_children(container_id.0, &child_ids);
                }
                for (i, key) in new_keys.iter().enumerate() {
                    if let Some(entry) = st.entries.get(key) {
                        backend.insert_child(container_id, entry.node_id, i as u32);
                    }
                }
            }

            st.keys = new_keys;
        });

        ViewNode {
            id: container_id,
            tag: "view".to_string(),
            children: Vec::new(),
            style: Style::new(),
            text_content: None,
        }
    }

    pub fn slider(&self, value: Signal<f64>, min: f64, max: f64) -> ViewNode {
        let id = ViewId::next();
        let backend = self.backend.clone();

        backend.create_view(id, "slider");
        backend.set_prop(id, "value", PropValue::F64(value.get()));
        backend.set_prop(id, "min", PropValue::F64(min));
        backend.set_prop(id, "max", PropValue::F64(max));
        self.register_focusable(id.0);

        let handler: Rc<dyn Fn(f64)> = Rc::new(move |v| value.set(v));
        self.value_change_handlers.borrow_mut().insert(id.0, handler);
        let vh = self.value_change_handlers.clone();
        let view_id = id.0;
        self.scope.borrow_mut().on_cleanup(move || {
            vh.borrow_mut().remove(&view_id);
        });

        let b = backend.clone();
        self.effect(move || {
            let val = value.get();
            b.set_prop(id, "value", PropValue::F64(val));
        });

        ViewNode {
            id,
            tag: "slider".to_string(),
            children: Vec::new(),
            style: Style::new().height(Val::Px(21.0)),
            text_content: None,
        }
    }

    pub fn dropdown(&self, options: &[&str], selected: Signal<usize>) -> ViewNode {
        let id = ViewId::next();
        let backend = self.backend.clone();

        backend.create_view(id, "dropdown");
        let options_str = options.join("\x1F");
        backend.set_prop(id, "options", PropValue::String(options_str));
        backend.set_prop(id, "selected", PropValue::F64(selected.get() as f64));
        self.register_focusable(id.0);

        let handler: Rc<dyn Fn(f64)> = Rc::new(move |v| selected.set(v as usize));
        self.value_change_handlers.borrow_mut().insert(id.0, handler);
        let vh = self.value_change_handlers.clone();
        let view_id = id.0;
        self.scope.borrow_mut().on_cleanup(move || {
            vh.borrow_mut().remove(&view_id);
        });

        let b = backend.clone();
        self.effect(move || {
            let val = selected.get();
            b.set_prop(id, "selected", PropValue::F64(val as f64));
        });

        ViewNode {
            id,
            tag: "dropdown".to_string(),
            children: Vec::new(),
            style: Style::new().height(Val::Px(24.0)),
            text_content: None,
        }
    }

    pub fn list<T, K, KF, BF, SF>(
        &self,
        items_fn: impl Fn() -> Vec<T> + 'static,
        key_fn: KF,
        builder: BF,
        on_select: SF,
    ) -> ViewNode
    where
        T: Clone + 'static,
        K: Hash + Eq + Clone + ToString + 'static,
        KF: Fn(&T) -> K + Clone + 'static,
        BF: Fn(&Cx, &T) -> ViewNode + 'static,
        SF: Fn(K) + 'static,
    {
        let selected: Signal<Option<String>> = self.signal(None);
        let on_select = Rc::new(on_select);

        let key_fn_clone = key_fn.clone();
        let content = self.for_each(
            items_fn,
            key_fn_clone,
            move |cx, item| {
                let k = key_fn(item);
                let key_str = k.to_string();
                let inner = builder(cx, item);

                let sel = selected;
                let ks = key_str.clone();
                let on_sel = on_select.clone();
                let k_clone = k.clone();

                let bg_signal = cx.signal(0x00000000u32);
                let bg = bg_signal;
                let ks_for_effect = ks.clone();
                cx.effect(move || {
                    let current = sel.get();
                    if current.as_deref() == Some(&ks_for_effect) {
                        bg.set(0x0066CCFF);
                    } else {
                        bg.set(0x00000000);
                    }
                });

                let row_id = ViewId::next();
                cx.backend().create_view(row_id, "view");
                cx.backend().insert_child(row_id, inner.id, 0);

                let callback: Rc<dyn Fn()> = Rc::new(move || {
                    sel.set(Some(ks.clone()));
                    on_sel(k_clone.clone());
                });
                cx.click_handlers.borrow_mut().insert(row_id.0, callback);
                let ch = cx.click_handlers.clone();
                let rid = row_id.0;
                cx.scope.borrow_mut().on_cleanup(move || {
                    ch.borrow_mut().remove(&rid);
                });

                let b = cx.backend.clone();
                cx.effect(move || {
                    let color = bg_signal.get();
                    b.set_prop(row_id, "background_color", PropValue::Color(color));
                });

                ViewNode {
                    id: row_id,
                    tag: "view".to_string(),
                    children: vec![inner],
                    style: Style::new(),
                    text_content: None,
                }
            },
        );

        self.scroll(content)
    }

    #[allow(clippy::type_complexity)]
    pub fn context_menu(&self, _child: ViewNode, _items: &[(&str, Box<dyn Fn()>)]) -> ViewNode {
        // TODO: implement context menu
        _child
    }

    pub fn segmented_control(&self, options: &[&str], selected: Signal<usize>) -> ViewNode {
        let id = ViewId::next();
        let backend = self.backend.clone();

        backend.create_view(id, "segmented");
        let options_str = options.join("\x1F");
        backend.set_prop(id, "options", PropValue::String(options_str));
        backend.set_prop(id, "selected", PropValue::F64(selected.get() as f64));
        self.register_focusable(id.0);

        let handler: Rc<dyn Fn(f64)> = Rc::new(move |v| selected.set(v as usize));
        self.value_change_handlers.borrow_mut().insert(id.0, handler);
        let vh = self.value_change_handlers.clone();
        let view_id = id.0;
        self.scope.borrow_mut().on_cleanup(move || {
            vh.borrow_mut().remove(&view_id);
        });

        let b = backend.clone();
        self.effect(move || {
            let val = selected.get();
            b.set_prop(id, "selected", PropValue::F64(val as f64));
        });

        ViewNode {
            id,
            tag: "segmented".to_string(),
            children: Vec::new(),
            style: Style::new().height(Val::Px(24.0)),
            text_content: None,
        }
    }

    pub fn stepper(&self, value: Signal<f64>, min: f64, max: f64, step: f64) -> ViewNode {
        let id = ViewId::next();
        let backend = self.backend.clone();

        backend.create_view(id, "stepper");
        backend.set_prop(id, "value", PropValue::F64(value.get()));
        backend.set_prop(id, "min", PropValue::F64(min));
        backend.set_prop(id, "max", PropValue::F64(max));
        backend.set_prop(id, "step", PropValue::F64(step));
        self.register_focusable(id.0);

        let handler: Rc<dyn Fn(f64)> = Rc::new(move |v| value.set(v));
        self.value_change_handlers.borrow_mut().insert(id.0, handler);
        let vh = self.value_change_handlers.clone();
        let view_id = id.0;
        self.scope.borrow_mut().on_cleanup(move || {
            vh.borrow_mut().remove(&view_id);
        });

        let b = backend.clone();
        self.effect(move || {
            let val = value.get();
            b.set_prop(id, "value", PropValue::F64(val));
        });

        ViewNode {
            id,
            tag: "stepper".to_string(),
            children: Vec::new(),
            style: Style::new().width(Val::Px(19.0)).height(Val::Px(27.0)),
            text_content: None,
        }
    }

    pub fn radio_group(&self, options: &[&str], selected: Signal<usize>) -> ViewNode {
        let items: Vec<ViewNode> = options
            .iter()
            .enumerate()
            .map(|(i, label)| {
                let sel = selected;
                let idx = i;
                let label_str = label.to_string();

                let radio_id = ViewId::next();
                self.backend.create_view(radio_id, "view");

                let text_node = self.text(&*label_str);
                self.backend.insert_child(radio_id, text_node.id, 0);

                let callback: Rc<dyn Fn()> = Rc::new(move || {
                    sel.set(idx);
                });
                self.click_handlers.borrow_mut().insert(radio_id.0, callback);
                let ch = self.click_handlers.clone();
                let rid = radio_id.0;
                self.scope.borrow_mut().on_cleanup(move || {
                    ch.borrow_mut().remove(&rid);
                });

                let b = self.backend.clone();
                self.effect(move || {
                    let current = sel.get();
                    let opacity = if current == idx { 1.0 } else { 0.5 };
                    b.set_prop(radio_id, "opacity", PropValue::F64(opacity));
                });

                ViewNode {
                    id: radio_id,
                    tag: "view".to_string(),
                    children: vec![text_node],
                    style: Style::new(),
                    text_content: None,
                }
            })
            .collect();

        self.v_stack(items)
    }

    pub fn search_field(&self, value: Signal<String>, placeholder: &str) -> ViewNode {
        let id = ViewId::next();
        let backend = self.backend.clone();
        let layout = self.layout.clone();

        backend.create_view(id, "searchfield");
        backend.set_prop(
            id,
            "placeholder",
            PropValue::String(placeholder.to_string()),
        );
        self.register_focusable(id.0);

        let b = backend.clone();
        let initial = value.get();
        let text_content = initial.clone();
        b.set_prop(id, "text", PropValue::String(initial));

        self.text_change_handlers.borrow_mut().insert(id.0, value);
        let th = self.text_change_handlers.clone();
        let view_id = id.0;
        self.scope.borrow_mut().on_cleanup(move || {
            th.borrow_mut().remove(&view_id);
        });

        let layout_for_effect = layout.clone();
        self.effect(move || {
            let val = value.get();
            b.set_prop(id, "text", PropValue::String(val.clone()));
            if let Some(ref l) = layout_for_effect {
                l.borrow_mut().update_text(id.0, val);
            }
        });

        ViewNode {
            id,
            tag: "searchfield".to_string(),
            children: Vec::new(),
            style: Style::new().height(Val::Px(24.0)),
            text_content: Some(text_content),
        }
    }

    #[allow(clippy::type_complexity)]
    pub fn tab_view(&self, tabs: Vec<(&str, Box<dyn Fn(&Cx) -> ViewNode>)>) -> ViewNode {
        let active_tab: Signal<usize> = self.signal(0);
        let tab_count = tabs.len();

        let mut labels: Vec<String> = Vec::with_capacity(tab_count);
        let mut builders: Vec<Box<dyn Fn(&Cx) -> ViewNode>> = Vec::with_capacity(tab_count);
        for (label, builder) in tabs {
            labels.push(label.to_string());
            builders.push(builder);
        }

        let mut tab_buttons: Vec<ViewNode> = labels
            .iter()
            .enumerate()
            .map(|(i, label)| {
                let at = active_tab;
                let btn_id = ViewId::next();
                self.backend.create_view(btn_id, "view");

                let text_node = self.text(&**label);
                self.backend.insert_child(btn_id, text_node.id, 0);

                let callback: Rc<dyn Fn()> = Rc::new(move || {
                    at.set(i);
                });
                self.click_handlers.borrow_mut().insert(btn_id.0, callback);
                let ch = self.click_handlers.clone();
                let bid = btn_id.0;
                self.scope.borrow_mut().on_cleanup(move || {
                    ch.borrow_mut().remove(&bid);
                });

                let b = self.backend.clone();
                self.effect(move || {
                    let current = at.get();
                    let opacity = if current == i { 1.0 } else { 0.5 };
                    b.set_prop(btn_id, "opacity", PropValue::F64(opacity));
                });

                ViewNode {
                    id: btn_id,
                    tag: "view".to_string(),
                    children: vec![text_node],
                    style: Style::new().padding_horizontal(8.0),
                    text_content: None,
                }
            })
            .collect();

        let tab_bar = self.h_stack(std::mem::take(&mut tab_buttons));

        let mut content_panels: Vec<ViewNode> = Vec::with_capacity(tab_count);
        for (i, builder) in builders.into_iter().enumerate() {
            let at = active_tab;
            let panel = self.show(move || at.get() == i, move |cx| builder(cx));
            content_panels.push(panel);
        }

        let content_container = self.v_stack(content_panels);
        self.v_stack(vec![tab_bar, content_container])
    }

    pub fn date_picker(&self, value: Signal<String>, mode: DatePickerMode) -> ViewNode {
        let id = ViewId::next();
        let backend = self.backend.clone();

        backend.create_view(id, "datepicker");
        backend.set_prop(
            id,
            "mode",
            PropValue::String(mode.as_str().to_string()),
        );
        self.register_focusable(id.0);

        let b = backend.clone();
        let initial = value.get();
        b.set_prop(id, "text", PropValue::String(initial));

        self.text_change_handlers.borrow_mut().insert(id.0, value);
        let th = self.text_change_handlers.clone();
        let view_id = id.0;
        self.scope.borrow_mut().on_cleanup(move || {
            th.borrow_mut().remove(&view_id);
        });

        self.effect(move || {
            let val = value.get();
            b.set_prop(id, "text", PropValue::String(val));
        });

        ViewNode {
            id,
            tag: "datepicker".to_string(),
            children: Vec::new(),
            style: Style::new().height(Val::Px(24.0)),
            text_content: None,
        }
    }

    pub fn toolbar(&self, items: Vec<ViewNode>) -> ViewNode {
        let mut bar = self.h_stack(items);
        bar.style = Style::new()
            .height(Val::Px(38.0))
            .gap(8.0)
            .padding_horizontal(12.0)
            .align_items(Align::Center)
            .border_width(1.0)
            .border_color(Color::hex("#333333"));
        bar
    }

    pub fn with_tooltip(&self, node: ViewNode, text: &str) -> ViewNode {
        if !text.is_empty() {
            self.backend.set_prop(node.id, "tooltip", PropValue::String(text.to_string()));
        }
        node
    }

    pub fn with_badge(&self, node: ViewNode, count: Signal<u32>) -> ViewNode {
        let wrapper_id = ViewId::next();
        self.backend.create_view(wrapper_id, "view");
        self.backend.insert_child(wrapper_id, node.id, 0);

        let badge_id = ViewId::next();
        self.backend.create_view(badge_id, "text");
        let initial = count.get();
        let text = if initial > 0 { format!("{}", initial) } else { String::new() };
        self.backend.set_prop(badge_id, "text", PropValue::String(text));
        self.backend.set_prop(badge_id, "badge", PropValue::Bool(true));
        self.backend.insert_child(wrapper_id, badge_id, 1);

        let b = self.backend.clone();
        self.effect(move || {
            let val = count.get();
            let text = if val > 0 { format!("{}", val) } else { String::new() };
            b.set_prop(badge_id, "text", PropValue::String(text));
        });

        ViewNode {
            id: wrapper_id,
            tag: "view".to_string(),
            children: vec![node, ViewNode {
                id: badge_id,
                tag: "text".to_string(),
                children: Vec::new(),
                style: Style::new(),
                text_content: Some(String::new()),
            }],
            style: Style::new(),
            text_content: None,
        }
    }

    pub fn disclosure_group(
        &self,
        label: &str,
        expanded: Signal<bool>,
        builder: impl Fn(&Cx) -> ViewNode + 'static,
    ) -> ViewNode {
        let label_str = label.to_string();
        let exp = expanded;

        let header = self.button(&format!("▶ {}", label_str), move || {
            exp.set(!exp.get());
        });

        let b = self.backend.clone();
        let header_id = header.id;
        let label_for_effect = label_str.clone();
        self.effect(move || {
            let is_expanded = exp.get();
            let prefix = if is_expanded { "▼" } else { "▶" };
            b.set_prop(header_id, "title", PropValue::String(format!("{} {}", prefix, label_for_effect)));
        });

        let content = self.show(move || expanded.get(), builder);
        self.v_stack(vec![header, content])
    }

    pub fn split_view(
        &self,
        left: ViewNode,
        right: ViewNode,
    ) -> ViewNode {
        let id = ViewId::next();
        self.backend.create_view(id, "splitview");
        self.backend.insert_child(id, left.id, 0);
        self.backend.insert_child(id, right.id, 1);

        ViewNode {
            id,
            tag: "splitview".to_string(),
            children: vec![left, right],
            style: Style::new().flex_grow(1.0),
            text_content: None,
        }
    }

    pub fn popover(
        &self,
        anchor: ViewNode,
        visible: Signal<bool>,
        content_builder: impl Fn(&Cx) -> ViewNode + 'static,
    ) -> ViewNode {
        let wrapper_id = ViewId::next();
        self.backend.create_view(wrapper_id, "view");
        self.backend.insert_child(wrapper_id, anchor.id, 0);

        let popover_container = self.show(
            move || visible.get(),
            move |cx| {
                let content = content_builder(cx);
                let pop_id = ViewId::next();
                cx.backend().create_view(pop_id, "popover");
                cx.backend().insert_child(pop_id, content.id, 0);
                ViewNode {
                    id: pop_id,
                    tag: "popover".to_string(),
                    children: vec![content],
                    style: Style::new(),
                    text_content: None,
                }
            },
        );
        self.backend.insert_child(wrapper_id, popover_container.id, 1);

        ViewNode {
            id: wrapper_id,
            tag: "view".to_string(),
            children: vec![anchor, popover_container],
            style: Style::new(),
            text_content: None,
        }
    }

    pub fn color_picker(&self, color: Signal<u32>) -> ViewNode {
        let id = ViewId::next();
        let backend = self.backend.clone();

        backend.create_view(id, "colorpicker");
        backend.set_prop(id, "color", PropValue::Color(color.get()));
        self.register_focusable(id.0);

        let handler: Rc<dyn Fn(f64)> = Rc::new(move |v| {
            color.set((v as u64 & 0xFFFFFFFF) as u32);
        });
        self.value_change_handlers.borrow_mut().insert(id.0, handler);
        let vh = self.value_change_handlers.clone();
        let view_id = id.0;
        self.scope.borrow_mut().on_cleanup(move || {
            vh.borrow_mut().remove(&view_id);
        });

        let b = backend.clone();
        self.effect(move || {
            let val = color.get();
            b.set_prop(id, "color", PropValue::Color(val));
        });

        ViewNode {
            id,
            tag: "colorpicker".to_string(),
            children: Vec::new(),
            style: Style::new().width(Val::Px(44.0)).height(Val::Px(44.0)),
            text_content: None,
        }
    }

    #[allow(clippy::type_complexity)]
    pub fn set_menu_bar(&self, menus: Vec<(&str, Vec<(&str, Rc<dyn Fn()>)>)>) {
        let mut all_specs: Vec<String> = Vec::new();
        for (menu_title, items) in &menus {
            let items_str: Vec<&str> = items.iter().map(|(label, _)| *label).collect();
            all_specs.push(format!("{}\x1F{}", menu_title, items_str.join("\x1F")));

            for (label, handler) in items {
                let key = format!("menu:{}:{}", menu_title, label);
                self.key_handlers.borrow_mut().insert(key.clone(), handler.clone());
                let kh = self.key_handlers.clone();
                let k = key.clone();
                self.scope.borrow_mut().on_cleanup(move || {
                    kh.borrow_mut().remove(&k);
                });
            }
        }
        let combined = all_specs.join("\x1E");
        self.backend.set_prop(ViewId::ROOT, "menu_bar", PropValue::String(combined));
    }

    pub fn animate(&self, id: ViewId, animation: &Animation, value: PropValue) {
        let key = match animation.property {
            ironwood_layout::animation::AnimProperty::Opacity => "opacity",
            ironwood_layout::animation::AnimProperty::Position => "position",
            ironwood_layout::animation::AnimProperty::Size => "size",
            ironwood_layout::animation::AnimProperty::BackgroundColor => "background_color",
            ironwood_layout::animation::AnimProperty::BorderColor => "border_color",
            ironwood_layout::animation::AnimProperty::Transform => "transform",
        };
        self.backend.animate_prop(
            id,
            key,
            value,
            animation.duration_ms,
            animation.easing.core_animation_name(),
        );
    }

    pub fn show_animated(
        &self,
        condition: impl Fn() -> bool + 'static,
        transition: Transition,
        builder: impl Fn(&Cx) -> ViewNode + 'static,
    ) -> ViewNode {
        let container_id = ViewId::next();
        self.backend.create_view(container_id, "view");
        if let Some(ref l) = self.layout {
            l.borrow_mut().add_container(container_id.0, &Style::new(), true, &[]);
        }

        let backend = self.backend.clone();
        let click_handlers = self.click_handlers.clone();
        let text_change_handlers = self.text_change_handlers.clone();
        let value_change_handlers = self.value_change_handlers.clone();
        let timer_callbacks = self.timer_callbacks.clone();
        let timer_ticks = self.timer_ticks.clone();
        let scroll_views = self.scroll_views.clone();
        let focusable_views = self.focusable_views.clone();
        let current_focus = self.current_focus.clone();
        let key_handlers = self.key_handlers.clone();
        let layout = self.layout.clone();
        let root_id = self.root_id;
        let current_child: Rc<RefCell<Option<(ViewNode, Scope)>>> = Rc::new(RefCell::new(None));
        let current = current_child.clone();
        let duration = transition.duration_ms();

        self.effect(move || {
            let visible = condition();
            let mut current = current.borrow_mut();

            if visible {
                if current.is_none() {
                    let child_cx = Cx {
                        scope: RefCell::new(Scope::new()),
                        backend: backend.clone(),
                        root_id,
                        click_handlers: click_handlers.clone(),
                        text_change_handlers: text_change_handlers.clone(),
                        value_change_handlers: value_change_handlers.clone(),
                        layout: layout.clone(),
                        timer_callbacks: timer_callbacks.clone(),
                        timer_ticks: timer_ticks.clone(),
                        scroll_views: scroll_views.clone(),
                        focusable_views: focusable_views.clone(),
                        current_focus: current_focus.clone(),
                        key_handlers: key_handlers.clone(),
                    };
                    let node = builder(&child_cx);
                    apply_visual_style_recursive(&node, &*backend);
                    if let Some(ref l) = layout {
                        register_node_in_layout(&node, l);
                        l.borrow_mut().insert_child(container_id.0, node.id.0, 0);
                    }
                    backend.set_prop(node.id, "opacity", PropValue::F64(0.0));
                    backend.insert_child(container_id, node.id, 0);
                    backend.animate_prop(
                        node.id,
                        "opacity",
                        PropValue::F64(1.0),
                        duration,
                        "easeInOut",
                    );
                    let scope = child_cx.scope.into_inner();
                    *current = Some((node, scope));
                }
            } else if let Some((node, scope)) = current.take() {
                backend.remove_view(node.id);
                if let Some(ref l) = layout {
                    l.borrow_mut().remove(node.id.0);
                }
                drop(scope);
            }
        });

        ViewNode {
            id: container_id,
            tag: "view".to_string(),
            children: Vec::new(),
            style: Style::new(),
            text_content: None,
        }
    }

    pub fn show_alert(&self, _title: &str, _message: &str) {
        // TODO: implement alert dialog
    }

    pub fn table(&self, _headers: &[&str]) -> ViewNode {
        self.text("TODO: table")
    }

    pub fn outline(&self) -> ViewNode {
        self.text("TODO: outline")
    }

    fn register_focusable(&self, view_id: u64) {
        self.focusable_views.borrow_mut().push(view_id);
        let fv = self.focusable_views.clone();
        let cf = self.current_focus.clone();
        self.scope.borrow_mut().on_cleanup(move || {
            fv.borrow_mut().retain(|&id| id != view_id);
            *cf.borrow_mut() = None;
        });
    }

    pub fn on_key(&self, shortcut: &str, handler: impl Fn() + 'static) {
        let parts: Vec<&str> = shortcut.split('+').collect();
        let key = if parts.len() > 1 {
            let mut mods: Vec<&str> = parts[..parts.len() - 1].to_vec();
            mods.sort_unstable();
            let mods_lower: Vec<String> = mods.iter().map(|m| m.to_lowercase()).collect();
            format!("{}+{}", mods_lower.join("+"), parts.last().unwrap().to_lowercase())
        } else {
            shortcut.to_lowercase()
        };
        self.key_handlers
            .borrow_mut()
            .insert(key.clone(), Rc::new(handler));
        let kh = self.key_handlers.clone();
        self.scope.borrow_mut().on_cleanup(move || {
            kh.borrow_mut().remove(&key);
        });
    }

    pub fn backend(&self) -> &dyn PlatformBackend {
        &*self.backend
    }

    /// Returns the number of registered focusable views.
    pub fn focusable_count(&self) -> usize {
        self.focusable_views.borrow().len()
    }

    /// Returns the shared key handlers map (for testing).
    pub fn key_handlers(&self) -> &KeyHandlers {
        &self.key_handlers
    }
}

fn apply_visual_style_recursive(node: &ViewNode, backend: &dyn PlatformBackend) {
    use crate::backend::PropValue;
    let style = &node.style;
    if let Some(bg) = &style.background {
        backend.set_prop(node.id, "background_color", PropValue::Color(bg.to_rgba_u32()));
    }
    if let Some(c) = &style.color {
        backend.set_prop(node.id, "text_color", PropValue::Color(c.to_rgba_u32()));
    }
    if let Some(size) = style.font_size {
        backend.set_prop(node.id, "font_size", PropValue::F64(size as f64));
    }
    if let Some(weight) = style.font_weight {
        backend.set_prop(node.id, "font_weight", PropValue::F64(weight as f64));
    }
    if style.border_radius > 0.0 {
        backend.set_prop(node.id, "corner_radius", PropValue::F64(style.border_radius as f64));
    }
    if style.border_width > 0.0 {
        backend.set_prop(node.id, "border_width", PropValue::F64(style.border_width as f64));
    }
    if let Some(bc) = &style.border_color {
        backend.set_prop(node.id, "border_color", PropValue::Color(bc.to_rgba_u32()));
    }
    if style.opacity < 1.0 {
        backend.set_prop(node.id, "opacity", PropValue::F64(style.opacity as f64));
    }
    for child in &node.children {
        apply_visual_style_recursive(child, backend);
    }
}

fn register_node_in_layout(node: &ViewNode, layout: &SharedLayout) {
    let mut l = layout.borrow_mut();
    register_node_recursive(node, &mut l);
}

fn register_node_recursive(node: &ViewNode, layout: &mut ironwood_layout::engine::LayoutEngine) {
    if layout.has_node(node.id.0) {
        return;
    }
    let is_container = !node.children.is_empty()
        || matches!(node.tag.as_str(), "v_stack" | "h_stack" | "scroll" | "canvas" | "view");

    if is_container {
        for child in &node.children {
            register_node_recursive(child, layout);
        }
        let child_ids: Vec<u64> = node.children.iter().map(|c| c.id.0).collect();
        let is_column = node.tag == "v_stack" || node.tag == "scroll" || node.tag == "canvas" || node.tag == "view";
        layout.add_container(node.id.0, &node.style, is_column, &child_ids);
    } else {
        let text_ctx = node.text_content.as_ref().map(|text| {
            let font_size = node.style.font_size.unwrap_or(14.0);
            let font_weight = node.style.font_weight.unwrap_or(400);
            ironwood_layout::engine::TextContext {
                text: text.clone(),
                font_family: "system".to_string(),
                font_size,
                font_weight,
            }
        });
        layout.add_leaf(node.id.0, &node.style, text_ctx);
    }
}

pub enum TextSource {
    Static(String),
    Reactive(Box<dyn FnMut() -> String>),
}

impl From<&str> for TextSource {
    fn from(s: &str) -> Self {
        TextSource::Static(s.to_string())
    }
}

impl From<String> for TextSource {
    fn from(s: String) -> Self {
        TextSource::Static(s)
    }
}

impl From<Signal<String>> for TextSource {
    fn from(s: Signal<String>) -> Self {
        TextSource::Reactive(Box::new(move || s.get()))
    }
}

impl From<Memo<String>> for TextSource {
    fn from(m: Memo<String>) -> Self {
        TextSource::Reactive(Box::new(move || m.get()))
    }
}

struct ForEachEntry {
    node_id: ViewId,
    scope: Scope,
}

struct ForEachState<K> {
    keys: Vec<K>,
    entries: HashMap<K, ForEachEntry>,
}
