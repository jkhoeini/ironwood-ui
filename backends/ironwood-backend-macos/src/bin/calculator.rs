use ironwood_ui::prelude::*;
use ironwood_backend_macos::MacOSBackend;
use ironwood_backend_macos::ffi;

fn main() {
    let vtable = unsafe { ffi::iw_swift_create_backend() };
    let backend = MacOSBackend::new(vtable);
    App::new(backend).mount_and_run(|cx| {
        cx.backend().set_window_prop("title", ironwood_runtime::backend::PropValue::String("Calculator".into()));
        cx.backend().set_window_prop("width", ironwood_runtime::backend::PropValue::F64(280.0));
        cx.backend().set_window_prop("height", ironwood_runtime::backend::PropValue::F64(380.0));
        example_calculator::calculator(cx)
    });
}
