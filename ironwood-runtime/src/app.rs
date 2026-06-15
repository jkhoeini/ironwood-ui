use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use ironwood_core::scope::Scope;
use ironwood_layout::engine::{LayoutEngine, TextContext};
use ironwood_layout::val::Val;

use crate::backend::{PlatformBackend, PropValue};
use crate::cx::{ClickHandlers, CurrentFocus, Cx, FocusableViews, KeyHandlers, ScrollViews, SharedLayout, TextChangeHandlers, TimerCallbacks, TimerTicks, ValueChangeHandlers};
use crate::view_id::ViewId;
use crate::view_node::ViewNode;

type ParentMap = Rc<RefCell<HashMap<u64, u64>>>;

pub struct App {
    backend: Rc<dyn PlatformBackend>,
}

impl App {
    pub fn new(backend: impl PlatformBackend + 'static) -> Self {
        Self {
            backend: Rc::new(backend),
        }
    }

    pub fn from_rc(backend: Rc<dyn PlatformBackend>) -> Self {
        Self { backend }
    }

    pub fn mount(self, builder: impl FnOnce(&Cx) -> ViewNode) -> MountedApp {
        let root_id = ViewId::ROOT;
        let layout: SharedLayout = Rc::new(RefCell::new(LayoutEngine::new()));
        let cx = Cx::with_layout(self.backend.clone(), root_id, layout.clone());
        let root_node = builder(&cx);
        let click_handlers = cx.click_handlers.clone();
        let text_change_handlers = cx.text_change_handlers.clone();
        let value_change_handlers = cx.value_change_handlers.clone();
        let timer_callbacks = cx.timer_callbacks.clone();
        let timer_ticks = cx.timer_ticks.clone();
        let scroll_views = cx.scroll_views.clone();
        let focusable_views = cx.focusable_views.clone();
        let current_focus = cx.current_focus.clone();
        let key_handlers = cx.key_handlers.clone();
        let scope = cx.scope.into_inner();

        self.backend.insert_child(root_id, root_node.id, 0);

        let parent_map: ParentMap = {
            let mut map = HashMap::new();
            build_parent_map(&root_node, &mut map);
            Rc::new(RefCell::new(map))
        };

        apply_visual_style(&root_node, &*self.backend);

        // Build layout tree from ViewNode — styles and text come from the nodes
        {
            let mut l = layout.borrow_mut();
            let root_style = root_node
                .style
                .clone()
                .width(Val::Percent(100.0))
                .height(Val::Percent(100.0));
            add_to_layout(&root_node, &mut l, Some(&root_style));
        }

        // Initial layout computation
        let (window_w, window_h) = self.backend.window_size();
        let root_view_id = root_node.id.0;
        compute_and_apply_layout(
            &layout,
            &self.backend,
            root_view_id,
            window_w,
            window_h,
            &scroll_views,
        );

        // Wire event callback: dispatch events, then relayout
        let layout_for_events = layout.clone();
        let backend_for_events = self.backend.clone();
        let ch = click_handlers.clone();
        let th = text_change_handlers.clone();
        let vh = value_change_handlers.clone();
        let tc = timer_callbacks.clone();
        let tt = timer_ticks.clone();
        let sv = scroll_views.clone();
        let fv = focusable_views.clone();
        let cf = current_focus.clone();
        let kh = key_handlers.clone();
        let pm = parent_map.clone();
        self.backend.set_event_callback(Box::new(move |json| {
            drain_timer_ticks(&tc, &tt);

            if let Some(event) = parse_event(json) {
                match event.event_type.as_str() {
                    "click" => {
                        let handlers = ch.borrow();
                        let parents = pm.borrow();
                        let mut id = event.view_id;
                        loop {
                            if let Some(handler) = handlers.get(&id) {
                                let h = handler.clone();
                                drop(handlers);
                                drop(parents);
                                h();
                                break;
                            }
                            if let Some(&parent) = parents.get(&id) {
                                id = parent;
                            } else {
                                break;
                            }
                        }
                    }
                    "text_change" => {
                        let signal = th.borrow().get(&event.view_id).copied();
                        if let Some(signal) = signal
                            && let Some(text) = event.value {
                                signal.set(text);
                            }
                    }
                    "value_change" => {
                        let handler = vh.borrow().get(&event.view_id).cloned();
                        if let Some(handler) = handler
                            && let Some(ref text) = event.value
                            && let Ok(v) = text.parse::<f64>() {
                                handler(v);
                            }
                    }
                    "key_down" => {
                        let key_name = extract_string(json, "\"key\":\"").unwrap_or_default();
                        let modifiers = extract_string(json, "\"modifiers\":\"").unwrap_or_default();

                        let key_str = normalize_key_shortcut(&modifiers, &key_name);

                        let handler = kh.borrow().get(&key_str).cloned();
                        if let Some(handler) = handler {
                            handler();
                        } else if key_name.eq_ignore_ascii_case("tab") {
                            let views = fv.borrow();
                            if !views.is_empty() {
                                let mut focus = cf.borrow_mut();
                                let backward = modifiers.to_lowercase().split('+').any(|m| m == "shift");
                                let len = views.len();
                                let next = match *focus {
                                    Some(idx) => {
                                        let clamped = idx.min(len.saturating_sub(1));
                                        if backward {
                                            if clamped == 0 { len - 1 } else { clamped - 1 }
                                        } else {
                                            (clamped + 1) % len
                                        }
                                    }
                                    None => {
                                        if backward { len - 1 } else { 0 }
                                    }
                                };
                                let view_id = views[next];
                                *focus = Some(next);
                                backend_for_events.make_first_responder(ViewId(view_id));
                            }
                        }
                    }
                    "resize" => {
                        if let (Some(w), Some(h)) = (extract_f32(json, "\"width\":"), extract_f32(json, "\"height\":")) {
                            backend_for_events.update_window_size(w, h);
                        }
                    }
                    "wake" => {}
                    _ => {}
                }
            }

            let (w, h) = backend_for_events.window_size();
            compute_and_apply_layout(
                &layout_for_events,
                &backend_for_events,
                root_view_id,
                w,
                h,
                &sv,
            );
        }));

        MountedApp {
            backend: self.backend,
            _root_node: root_node,
            _scope: scope,
            _layout: layout,
            _click_handlers: click_handlers,
            _text_change_handlers: text_change_handlers,
            _value_change_handlers: value_change_handlers,
            _timer_callbacks: timer_callbacks,
            _timer_ticks: timer_ticks,
            _scroll_views: scroll_views,
            _focusable_views: focusable_views,
            _current_focus: current_focus,
            _key_handlers: key_handlers,
            _parent_map: parent_map,
        }
    }

    pub fn mount_and_run(self, builder: impl FnOnce(&Cx) -> ViewNode) {
        let app = self.mount(builder);
        app.backend.run_loop();
    }
}

fn compute_and_apply_layout(
    layout: &SharedLayout,
    backend: &Rc<dyn PlatformBackend>,
    root_view_id: u64,
    width: f32,
    height: f32,
    scroll_views: &ScrollViews,
) {
    let b = backend.clone();
    let measure = move |text: &str, family: &str, size: f32, weight: u16, max_w: f32| {
        b.measure_text(text, family, size, weight, max_w)
    };
    let (frames, content_sizes) = {
        let mut l = layout.borrow_mut();
        l.compute(root_view_id, width, height, &measure);
        let frames = l.collect_changed_frames(root_view_id);
        let content_sizes: Vec<(u64, f32, f32)> = scroll_views
            .borrow()
            .iter()
            .filter_map(|&sv_id| l.content_size(sv_id).map(|(w, h)| (sv_id, w, h)))
            .collect();
        (frames, content_sizes)
    };
    for (view_id, frame) in &frames {
        backend.set_frame(ViewId(*view_id), frame.x, frame.y, frame.w, frame.h);
    }
    for (sv_id, w, h) in &content_sizes {
        backend.set_content_size(ViewId(*sv_id), *w, *h);
    }
}

fn apply_visual_style(node: &ViewNode, backend: &dyn PlatformBackend) {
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
    if style.italic {
        backend.set_prop(node.id, "italic", PropValue::Bool(true));
    }
    if let Some(ref family) = style.font_family {
        backend.set_prop(node.id, "font_family", PropValue::String(family.clone()));
    }
    if style.underline {
        backend.set_prop(node.id, "underline", PropValue::Bool(true));
    }
    if style.strikethrough {
        backend.set_prop(node.id, "strikethrough", PropValue::Bool(true));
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
        apply_visual_style(child, backend);
    }
}

fn add_to_layout(
    node: &ViewNode,
    layout: &mut LayoutEngine,
    style_override: Option<&ironwood_layout::style::Style>,
) {
    let style = style_override.unwrap_or(&node.style);

    if layout.has_node(node.id.0) {
        let is_column = node.tag == "v_stack" || node.tag == "scroll" || node.tag == "view" || node.tag == "glass";
        layout.update_style(node.id.0, style, is_column);
        return;
    }

    let is_container = !node.children.is_empty()
        || matches!(node.tag.as_str(), "v_stack" | "h_stack" | "scroll" | "view" | "glass");

    if is_container {
        for child in &node.children {
            add_to_layout(child, layout, None);
        }
        let child_ids: Vec<u64> = node.children.iter().map(|c| c.id.0).collect();
        let is_column = node.tag == "v_stack" || node.tag == "scroll" || node.tag == "view" || node.tag == "glass";
        layout.add_container(node.id.0, style, is_column, &child_ids);
    } else {
        let text_ctx = node.text_content.as_ref().map(|text| {
            let font_size = style.font_size.unwrap_or(14.0);
            let font_weight = style.font_weight.unwrap_or(400);
            TextContext {
                text: text.clone(),
                font_family: "system".to_string(),
                font_size,
                font_weight,
            }
        });
        layout.add_leaf(node.id.0, style, text_ctx);
    }
}

struct ParsedEvent {
    view_id: u64,
    event_type: String,
    value: Option<String>,
}

fn parse_event(json: &str) -> Option<ParsedEvent> {
    let view_id = extract_u64(json, "\"view_id\":")?;
    let event_type = extract_string(json, "\"type\":\"")?;
    let value = extract_string(json, "\"text\":\"")
        .or_else(|| extract_string(json, "\"value\":\""));

    Some(ParsedEvent {
        view_id,
        event_type,
        value,
    })
}

fn extract_f32(json: &str, prefix: &str) -> Option<f32> {
    let start = json.find(prefix)? + prefix.len();
    let rest = &json[start..];
    let end = rest.find(|c: char| !c.is_ascii_digit() && c != '.' && c != '-').unwrap_or(rest.len());
    if end == 0 { return None; }
    rest[..end].parse().ok()
}

fn extract_u64(json: &str, prefix: &str) -> Option<u64> {
    let start = json.find(prefix)? + prefix.len();
    let rest = &json[start..];
    let end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
    if end == 0 {
        return None;
    }
    rest[..end].parse().ok()
}

fn extract_string(json: &str, prefix: &str) -> Option<String> {
    let start = json.find(prefix)? + prefix.len();
    let rest = &json[start..];
    // Walk forward, handling escaped quotes
    let mut result = String::new();
    let mut chars = rest.chars();
    loop {
        match chars.next()? {
            '\\' => {
                match chars.next()? {
                    '"' => result.push('"'),
                    '\\' => result.push('\\'),
                    'n' => result.push('\n'),
                    other => {
                        result.push('\\');
                        result.push(other);
                    }
                }
            }
            '"' => break,
            c => result.push(c),
        }
    }
    Some(result)
}

pub struct MountedApp {
    backend: Rc<dyn PlatformBackend>,
    _root_node: ViewNode,
    _scope: Scope,
    _layout: SharedLayout,
    _click_handlers: ClickHandlers,
    _text_change_handlers: TextChangeHandlers,
    _value_change_handlers: ValueChangeHandlers,
    _timer_callbacks: TimerCallbacks,
    _timer_ticks: TimerTicks,
    _scroll_views: ScrollViews,
    _focusable_views: FocusableViews,
    _current_focus: CurrentFocus,
    _key_handlers: KeyHandlers,
    _parent_map: ParentMap,
}

pub(crate) fn normalize_key_shortcut(modifiers: &str, key: &str) -> String {
    if modifiers.is_empty() {
        return key.to_lowercase();
    }
    let mods_lower = modifiers.to_lowercase();
    let mut parts: Vec<&str> = mods_lower.split('+').collect();
    parts.sort_unstable();
    let key_lower = key.to_lowercase();
    format!("{}+{}", parts.join("+"), key_lower)
}

fn build_parent_map(node: &ViewNode, map: &mut HashMap<u64, u64>) {
    for child in &node.children {
        map.insert(child.id.0, node.id.0);
        build_parent_map(child, map);
    }
}

fn drain_timer_ticks(callbacks: &TimerCallbacks, ticks: &TimerTicks) {
    let ids: Vec<usize> = {
        let mut t = ticks.lock().unwrap();
        std::mem::take(&mut *t)
    };
    if !ids.is_empty() {
        let mut cbs = callbacks.borrow_mut();
        for id in ids {
            if let Some(cb) = cbs.get_mut(id) {
                cb();
            }
        }
    }
}

impl MountedApp {
    pub fn backend(&self) -> &dyn PlatformBackend {
        &*self.backend
    }
}

impl Drop for MountedApp {
    fn drop(&mut self) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_click_event() {
        let json = r#"{"view_id":5,"type":"click"}"#;
        let event = parse_event(json).unwrap();
        assert_eq!(event.view_id, 5);
        assert_eq!(event.event_type, "click");
        assert!(event.value.is_none());
    }

    #[test]
    fn parse_text_change_event() {
        let json = r#"{"view_id":7,"type":"text_change","value":"hello"}"#;
        let event = parse_event(json).unwrap();
        assert_eq!(event.view_id, 7);
        assert_eq!(event.event_type, "text_change");
        assert_eq!(event.value.as_deref(), Some("hello"));
    }

    #[test]
    fn parse_value_with_escaped_quotes() {
        let json = r#"{"view_id":1,"type":"text_change","value":"a\"b"}"#;
        let event = parse_event(json).unwrap();
        assert_eq!(event.value.as_deref(), Some("a\"b"));
    }

    #[test]
    fn parse_empty_string_returns_none() {
        assert!(parse_event("").is_none());
    }

    #[test]
    fn parse_malformed_json_returns_none() {
        assert!(parse_event("{broken").is_none());
    }

    #[test]
    fn parse_missing_type_returns_none() {
        assert!(parse_event(r#"{"view_id":1}"#).is_none());
    }

    #[test]
    fn parse_large_view_id() {
        let json = r#"{"view_id":999999999,"type":"click"}"#;
        let event = parse_event(json).unwrap();
        assert_eq!(event.view_id, 999999999);
    }
}
