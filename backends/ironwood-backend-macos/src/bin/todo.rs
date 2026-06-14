use ironwood_ui::prelude::*;
use ironwood_backend_macos::MacOSBackend;
use ironwood_backend_macos::ffi;

fn main() {
    let vtable = unsafe { ffi::iw_swift_create_backend() };
    let backend = MacOSBackend::new(vtable);
    let app = App::new(backend);
    app.mount_and_run(|cx| {
        cx.backend().set_window_prop("title", ironwood_runtime::backend::PropValue::String("Todos".into()));
        cx.backend().set_window_prop("width", ironwood_runtime::backend::PropValue::F64(440.0));
        cx.backend().set_window_prop("height", ironwood_runtime::backend::PropValue::F64(560.0));
        example_todo::todo_app(cx)
    });
}
