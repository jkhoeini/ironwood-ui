use std::ffi::{c_char, c_void, CStr, CString};
use std::ptr;

#[repr(C)]
pub struct IWSize {
    pub width: f32,
    pub height: f32,
}

#[repr(u32)]
pub enum IWPropValueTag {
    F64 = 0,
    Bool = 1,
    String = 2,
    Color = 3,
    Null = 4,
    Bytes = 5,
}

#[repr(C)]
pub struct IWPropValue {
    pub tag: IWPropValueTag,
    pub f64_val: f64,
    pub bool_val: bool,
    pub color_val: u32,
    pub string_val: *const c_char,
    pub bytes_ptr: *const u8,
    pub bytes_len: u64,
}

impl IWPropValue {
    pub fn null() -> Self {
        Self {
            tag: IWPropValueTag::Null,
            f64_val: 0.0,
            bool_val: false,
            color_val: 0,
            string_val: ptr::null(),
            bytes_ptr: ptr::null(),
            bytes_len: 0,
        }
    }
}

pub type IWEventCallbackFn = unsafe extern "C" fn(ctx: *mut c_void, event_json: *const c_char);

#[repr(C)]
pub struct IWBackendVTable {
    pub ctx: *mut c_void,
    pub create_view: unsafe extern "C" fn(ctx: *mut c_void, id: u64, tag: *const c_char),
    pub remove_view: unsafe extern "C" fn(ctx: *mut c_void, id: u64),
    pub set_prop:
        unsafe extern "C" fn(ctx: *mut c_void, id: u64, key: *const c_char, value: IWPropValue),
    pub set_frame: unsafe extern "C" fn(ctx: *mut c_void, id: u64, x: f32, y: f32, w: f32, h: f32),
    pub insert_child: unsafe extern "C" fn(ctx: *mut c_void, parent: u64, child: u64, index: u32),
    pub remove_child: unsafe extern "C" fn(ctx: *mut c_void, parent: u64, child: u64),
    pub move_child:
        unsafe extern "C" fn(ctx: *mut c_void, parent: u64, child: u64, new_index: u32),
    pub set_content_size: unsafe extern "C" fn(ctx: *mut c_void, id: u64, w: f32, h: f32),
    pub measure_text: unsafe extern "C" fn(
        ctx: *mut c_void,
        text: *const c_char,
        font_family: *const c_char,
        font_size: f32,
        font_weight: u16,
        max_width: f32,
    ) -> IWSize,
    pub set_event_callback:
        unsafe extern "C" fn(ctx: *mut c_void, cb: IWEventCallbackFn, cb_ctx: *mut c_void),
    pub make_first_responder: unsafe extern "C" fn(ctx: *mut c_void, id: u64),
    pub set_window_prop:
        unsafe extern "C" fn(ctx: *mut c_void, key: *const c_char, value: IWPropValue),
    pub run_loop: unsafe extern "C" fn(ctx: *mut c_void),
    pub stop_loop: unsafe extern "C" fn(ctx: *mut c_void),
    pub wake_main_thread: unsafe extern "C" fn(ctx: *mut c_void),
    pub destroy: unsafe extern "C" fn(ctx: *mut c_void),
    pub animate_prop: unsafe extern "C" fn(
        ctx: *mut c_void,
        id: u64,
        key: *const c_char,
        value: IWPropValue,
        duration_ms: u32,
        easing: *const c_char,
    ),
}

unsafe impl Send for IWBackendVTable {}
unsafe impl Sync for IWBackendVTable {}

pub(crate) fn to_c_string(s: &str) -> CString {
    CString::new(s).unwrap_or_else(|_| CString::new("").unwrap())
}

/// # Safety
/// `ptr` must be a valid, null-terminated C string or null.
pub unsafe fn from_c_str<'a>(ptr: *const c_char) -> &'a str {
    if ptr.is_null() {
        ""
    } else {
        unsafe { CStr::from_ptr(ptr) }
            .to_str()
            .unwrap_or("")
    }
}

unsafe extern "C" {
    pub fn iw_swift_create_backend() -> IWBackendVTable;
}
