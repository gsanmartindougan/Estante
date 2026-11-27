use super::super::*;

pub(super) fn register_pointer_callbacks(window: &ListWindow) {
    let weak_for_cursor = window.as_weak();
    window
        .window()
        .on_winit_window_event(move |slint_window, event| {
            match event {
                NativeWindowEvent::CursorMoved { .. }
                | NativeWindowEvent::MouseInput { .. }
                | NativeWindowEvent::MouseWheel { .. } => {
                    let _ = slint_window
                        .with_winit_window(|native_window| native_window.set_cursor_visible(true));
                    if let Some(window) = weak_for_cursor.upgrade() {
                        window.set_controller_input_active(false);
                    }
                }
                NativeWindowEvent::CursorLeft { .. } => {
                    let _ = slint_window
                        .with_winit_window(|native_window| native_window.set_cursor_visible(true));
                }
                NativeWindowEvent::Focused(focused) if !*focused => {
                    let _ = slint_window
                        .with_winit_window(|native_window| native_window.set_cursor_visible(true));
                }
                _ => (),
            }
            EventResult::Propagate
        });
}
