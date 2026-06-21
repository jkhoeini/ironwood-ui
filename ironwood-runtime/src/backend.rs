use crate::view_id::ViewId;
use std::fmt;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub enum PropValue {
    F64(f64),
    Bool(bool),
    String(String),
    Color(u32),
    Bytes(Vec<u8>),
    Null,
}

impl fmt::Display for PropValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PropValue::F64(v) => write!(f, "{v}"),
            PropValue::Bool(v) => write!(f, "{v}"),
            PropValue::String(v) => write!(f, "{v}"),
            PropValue::Color(v) => write!(f, "#{v:08x}"),
            PropValue::Bytes(v) => write!(f, "<{} bytes>", v.len()),
            PropValue::Null => write!(f, "null"),
        }
    }
}

pub type EventCallback = Box<dyn Fn(&str)>;

pub trait PlatformBackend {
    fn create_view(&self, id: ViewId, tag: &str);
    fn remove_view(&self, id: ViewId);
    fn set_prop(&self, id: ViewId, key: &str, value: PropValue);
    fn set_frame(&self, id: ViewId, x: f32, y: f32, w: f32, h: f32);
    fn insert_child(&self, parent: ViewId, child: ViewId, index: u32);
    fn remove_child(&self, parent: ViewId, child: ViewId);
    fn move_child(&self, parent: ViewId, child: ViewId, new_index: u32);
    fn set_content_size(&self, id: ViewId, w: f32, h: f32);
    fn measure_text(
        &self,
        text: &str,
        font_family: &str,
        font_size: f32,
        font_weight: u16,
        max_width: f32,
    ) -> (f32, f32);
    fn set_event_callback(&self, callback: EventCallback);
    fn make_first_responder(&self, id: ViewId);
    fn set_window_prop(&self, key: &str, value: PropValue);
    fn run_loop(&self);
    fn stop_loop(&self);
    fn wake_main_thread(&self);
    fn animate_prop(
        &self,
        _id: ViewId,
        _key: &str,
        _value: PropValue,
        _duration_ms: u32,
        _easing: &str,
    ) {
    }
    fn wake_sender(&self) -> Option<Arc<dyn Fn() + Send + Sync>> { None }
    fn window_size(&self) -> (f32, f32) { (800.0, 600.0) }
    fn update_window_size(&self, _w: f32, _h: f32) {}
    fn destroy(&self);
}
