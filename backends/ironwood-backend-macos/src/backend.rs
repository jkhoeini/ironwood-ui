use ironwood_runtime::backend::{EventCallback, PlatformBackend, PropValue};
use ironwood_runtime::view_id::ViewId;

use crate::ffi::{to_c_string, IWBackendVTable, IWPropValue, IWPropValueTag};
use std::cell::RefCell;
use std::ffi::{c_char, c_void};
use std::sync::Arc;

pub struct MacOSBackend {
    vtable: IWBackendVTable,
    event_ctx: RefCell<Option<*mut c_void>>,
    window_width: RefCell<f32>,
    window_height: RefCell<f32>,
}

impl MacOSBackend {
    pub fn new(vtable: IWBackendVTable) -> Self {
        Self {
            vtable,
            event_ctx: RefCell::new(None),
            window_width: RefCell::new(800.0),
            window_height: RefCell::new(600.0),
        }
    }

    fn prop_to_c(&self, value: &PropValue) -> (IWPropValue, Option<std::ffi::CString>) {
        match value {
            PropValue::F64(v) => (
                IWPropValue {
                    tag: IWPropValueTag::F64,
                    f64_val: *v,
                    bool_val: false,
                    color_val: 0,
                    string_val: std::ptr::null(),
                    bytes_ptr: std::ptr::null(),
                    bytes_len: 0,
                },
                None,
            ),
            PropValue::Bool(v) => (
                IWPropValue {
                    tag: IWPropValueTag::Bool,
                    f64_val: 0.0,
                    bool_val: *v,
                    color_val: 0,
                    string_val: std::ptr::null(),
                    bytes_ptr: std::ptr::null(),
                    bytes_len: 0,
                },
                None,
            ),
            PropValue::String(v) => {
                let cs = to_c_string(v);
                let ptr = cs.as_ptr();
                (
                    IWPropValue {
                        tag: IWPropValueTag::String,
                        f64_val: 0.0,
                        bool_val: false,
                        color_val: 0,
                        string_val: ptr,
                        bytes_ptr: std::ptr::null(),
                        bytes_len: 0,
                    },
                    Some(cs),
                )
            }
            PropValue::Color(v) => (
                IWPropValue {
                    tag: IWPropValueTag::Color,
                    f64_val: 0.0,
                    bool_val: false,
                    color_val: *v,
                    string_val: std::ptr::null(),
                    bytes_ptr: std::ptr::null(),
                    bytes_len: 0,
                },
                None,
            ),
            PropValue::Bytes(v) => (
                IWPropValue {
                    tag: IWPropValueTag::Bytes,
                    f64_val: 0.0,
                    bool_val: false,
                    color_val: 0,
                    string_val: std::ptr::null(),
                    bytes_ptr: v.as_ptr(),
                    bytes_len: v.len() as u64,
                },
                None,
            ),
            PropValue::Null => (IWPropValue::null(), None),
        }
    }
}

impl PlatformBackend for MacOSBackend {
    fn create_view(&self, id: ViewId, tag: &str) {
        let tag_c = to_c_string(tag);
        unsafe { (self.vtable.create_view)(self.vtable.ctx, id.0, tag_c.as_ptr()) };
    }

    fn remove_view(&self, id: ViewId) {
        unsafe { (self.vtable.remove_view)(self.vtable.ctx, id.0) };
    }

    fn set_prop(&self, id: ViewId, key: &str, value: PropValue) {
        let key_c = to_c_string(key);
        let (val_c, _keep) = self.prop_to_c(&value);
        unsafe { (self.vtable.set_prop)(self.vtable.ctx, id.0, key_c.as_ptr(), val_c) };
    }

    fn set_frame(&self, id: ViewId, x: f32, y: f32, w: f32, h: f32) {
        unsafe { (self.vtable.set_frame)(self.vtable.ctx, id.0, x, y, w, h) };
    }

    fn insert_child(&self, parent: ViewId, child: ViewId, index: u32) {
        unsafe { (self.vtable.insert_child)(self.vtable.ctx, parent.0, child.0, index) };
    }

    fn remove_child(&self, parent: ViewId, child: ViewId) {
        unsafe { (self.vtable.remove_child)(self.vtable.ctx, parent.0, child.0) };
    }

    fn move_child(&self, parent: ViewId, child: ViewId, new_index: u32) {
        unsafe { (self.vtable.move_child)(self.vtable.ctx, parent.0, child.0, new_index) };
    }

    fn set_content_size(&self, id: ViewId, w: f32, h: f32) {
        unsafe { (self.vtable.set_content_size)(self.vtable.ctx, id.0, w, h) };
    }

    fn measure_text(
        &self,
        text: &str,
        font_family: &str,
        font_size: f32,
        font_weight: u16,
        max_width: f32,
    ) -> (f32, f32) {
        let text_c = to_c_string(text);
        let family_c = to_c_string(font_family);
        let size = unsafe {
            (self.vtable.measure_text)(
                self.vtable.ctx,
                text_c.as_ptr(),
                family_c.as_ptr(),
                font_size,
                font_weight,
                max_width,
            )
        };
        (size.width, size.height)
    }

    fn set_event_callback(&self, callback: EventCallback) {
        let mut ctx = self.event_ctx.borrow_mut();
        if let Some(old_raw) = ctx.take() {
            drop(unsafe { Box::from_raw(old_raw as *mut EventCallback) });
        }
        let boxed = Box::new(callback);
        let raw = Box::into_raw(boxed) as *mut c_void;
        *ctx = Some(raw);
        drop(ctx);

        unsafe extern "C" fn trampoline(ctx: *mut c_void, event_json: *const c_char) {
            let cb = unsafe { &*(ctx as *const EventCallback) };
            let json = if event_json.is_null() {
                ""
            } else {
                unsafe { std::ffi::CStr::from_ptr(event_json) }
                    .to_str()
                    .unwrap_or("")
            };
            cb(json);
        }

        unsafe {
            (self.vtable.set_event_callback)(self.vtable.ctx, trampoline, raw);
        }
    }

    fn make_first_responder(&self, id: ViewId) {
        unsafe { (self.vtable.make_first_responder)(self.vtable.ctx, id.0) };
    }

    fn set_window_prop(&self, key: &str, value: PropValue) {
        match (key, &value) {
            ("width", PropValue::F64(w)) => *self.window_width.borrow_mut() = *w as f32,
            ("height", PropValue::F64(h)) => *self.window_height.borrow_mut() = *h as f32,
            _ => {}
        }
        let key_c = to_c_string(key);
        let (val_c, _keep) = self.prop_to_c(&value);
        unsafe { (self.vtable.set_window_prop)(self.vtable.ctx, key_c.as_ptr(), val_c) };
    }

    fn window_size(&self) -> (f32, f32) {
        (*self.window_width.borrow(), *self.window_height.borrow())
    }

    fn update_window_size(&self, w: f32, h: f32) {
        *self.window_width.borrow_mut() = w;
        *self.window_height.borrow_mut() = h;
    }

    fn run_loop(&self) {
        unsafe { (self.vtable.run_loop)(self.vtable.ctx) };
    }

    fn stop_loop(&self) {
        unsafe { (self.vtable.stop_loop)(self.vtable.ctx) };
    }

    fn wake_main_thread(&self) {
        unsafe { (self.vtable.wake_main_thread)(self.vtable.ctx) };
    }

    fn wake_sender(&self) -> Option<Arc<dyn Fn() + Send + Sync>> {
        struct WakeFn {
            ctx: *mut c_void,
            f: unsafe extern "C" fn(*mut c_void),
        }
        unsafe impl Send for WakeFn {}
        unsafe impl Sync for WakeFn {}
        impl WakeFn {
            fn call(&self) {
                unsafe { (self.f)(self.ctx) }
            }
        }

        let wf = WakeFn {
            ctx: self.vtable.ctx,
            f: self.vtable.wake_main_thread,
        };
        Some(Arc::new(move || wf.call()))
    }

    fn animate_prop(
        &self,
        id: ViewId,
        key: &str,
        value: PropValue,
        duration_ms: u32,
        easing: &str,
    ) {
        let key_c = to_c_string(key);
        let easing_c = to_c_string(easing);
        let (val_c, _keep) = self.prop_to_c(&value);
        unsafe {
            (self.vtable.animate_prop)(
                self.vtable.ctx,
                id.0,
                key_c.as_ptr(),
                val_c,
                duration_ms,
                easing_c.as_ptr(),
            )
        };
    }

    fn destroy(&self) {
        // No-op: Drop calls vtable.destroy to prevent double-free
    }
}

impl Drop for MacOSBackend {
    fn drop(&mut self) {
        if let Some(ctx) = self.event_ctx.borrow().as_ref() {
            let _ = unsafe { Box::from_raw(*ctx as *mut EventCallback) };
        }
        unsafe { (self.vtable.destroy)(self.vtable.ctx) };
    }
}
