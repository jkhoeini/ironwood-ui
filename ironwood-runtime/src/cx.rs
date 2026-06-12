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

use ironwood_layout::engine::LayoutEngine;
use ironwood_layout::style::Style;
use ironwood_layout::val::Val;

use crate::backend::{PlatformBackend, PropValue};
use crate::view_id::ViewId;
use crate::view_node::ViewNode;

pub(crate) type ClickHandlers = Rc<RefCell<HashMap<u64, Rc<dyn Fn()>>>>;
pub(crate) type TextChangeHandlers = Rc<RefCell<HashMap<u64, Signal<String>>>>;
pub(crate) type SharedLayout = Rc<RefCell<LayoutEngine>>;
pub(crate) type TimerCallbacks = Rc<RefCell<Vec<Box<dyn FnMut()>>>>;
pub(crate) type TimerTicks = Arc<Mutex<Vec<usize>>>;
pub(crate) type ScrollViews = Rc<RefCell<Vec<u64>>>;

pub struct Cx {
    pub(crate) scope: RefCell<Scope>,
    pub(crate) backend: Rc<dyn PlatformBackend>,
    pub(crate) root_id: ViewId,
    pub(crate) click_handlers: ClickHandlers,
    pub(crate) text_change_handlers: TextChangeHandlers,
    pub(crate) layout: Option<SharedLayout>,
    pub(crate) timer_callbacks: TimerCallbacks,
    pub(crate) timer_ticks: TimerTicks,
    pub(crate) scroll_views: ScrollViews,
}

impl Cx {
    pub fn new(backend: Rc<dyn PlatformBackend>, root_id: ViewId) -> Self {
        Self {
            scope: RefCell::new(Scope::new()),
            backend,
            root_id,
            click_handlers: Rc::new(RefCell::new(HashMap::new())),
            text_change_handlers: Rc::new(RefCell::new(HashMap::new())),
            layout: None,
            timer_callbacks: Rc::new(RefCell::new(Vec::new())),
            timer_ticks: Arc::new(Mutex::new(Vec::new())),
            scroll_views: Rc::new(RefCell::new(Vec::new())),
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
            layout: Some(layout),
            timer_callbacks: Rc::new(RefCell::new(Vec::new())),
            timer_ticks: Arc::new(Mutex::new(Vec::new())),
            scroll_views: Rc::new(RefCell::new(Vec::new())),
        }
    }

    fn child(&self) -> Self {
        Self {
            scope: RefCell::new(Scope::new()),
            backend: self.backend.clone(),
            root_id: self.root_id,
            click_handlers: self.click_handlers.clone(),
            text_change_handlers: self.text_change_handlers.clone(),
            layout: self.layout.clone(),
            timer_callbacks: self.timer_callbacks.clone(),
            timer_ticks: self.timer_ticks.clone(),
            scroll_views: self.scroll_views.clone(),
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
            style: Style::new(),
            text_content: None,
        }
    }

    pub fn button(&self, label: &str, on_click: impl Fn() + 'static) -> ViewNode {
        let id = ViewId::next();
        let backend = self.backend.clone();

        backend.create_view(id, "button");
        backend.set_prop(id, "title", PropValue::String(label.to_string()));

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

    pub fn v_stack(&self, children: Vec<ViewNode>) -> ViewNode {
        self.stack("v_stack", children)
    }

    pub fn h_stack(&self, children: Vec<ViewNode>) -> ViewNode {
        self.stack("h_stack", children)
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
            style: Style::new().height(Val::Px(24.0)).flex_grow(1.0),
            text_content: Some(text_content),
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
        let timer_callbacks = self.timer_callbacks.clone();
        let timer_ticks = self.timer_ticks.clone();
        let scroll_views = self.scroll_views.clone();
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
                        layout: layout.clone(),
                        timer_callbacks: timer_callbacks.clone(),
                        timer_ticks: timer_ticks.clone(),
                        scroll_views: scroll_views.clone(),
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
        let timer_callbacks = self.timer_callbacks.clone();
        let timer_ticks = self.timer_ticks.clone();
        let scroll_views = self.scroll_views.clone();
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
                if let DiffOp::Remove { key } = op {
                    if let Some(entry) = st.entries.remove(key) {
                        backend.remove_view(entry.node_id);
                        if let Some(ref l) = layout {
                            l.borrow_mut().remove(entry.node_id.0);
                        }
                        drop(entry.scope);
                    }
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
                        layout: layout.clone(),
                        timer_callbacks: timer_callbacks.clone(),
                        timer_ticks: timer_ticks.clone(),
                        scroll_views: scroll_views.clone(),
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

    pub fn backend(&self) -> &dyn PlatformBackend {
        &*self.backend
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
    register_node_recursive(node, &mut *l);
}

fn register_node_recursive(node: &ViewNode, layout: &mut ironwood_layout::engine::LayoutEngine) {
    if layout.has_node(node.id.0) {
        return;
    }
    let is_container = !node.children.is_empty()
        || matches!(node.tag.as_str(), "v_stack" | "h_stack" | "scroll" | "view");

    if is_container {
        for child in &node.children {
            register_node_recursive(child, layout);
        }
        let child_ids: Vec<u64> = node.children.iter().map(|c| c.id.0).collect();
        let is_column = node.tag == "v_stack" || node.tag == "scroll" || node.tag == "view";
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
