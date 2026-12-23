//! Puts the icon where each system shows it. eframe does so once, as the window opens; later changes are made here.

use super::Look;
use eframe::egui;

/// The Dock: winit has no window icon on macOS. The bundled icon comes back when the app quits.
#[cfg(target_os = "macos")]
pub(super) fn show(look: &Look, _ctx: &egui::Context, _frame: &eframe::Frame) {
    use objc2::{AllocAnyThread, MainThreadMarker};
    use objc2_app_kit::{NSApplication, NSImage};
    use objc2_foundation::NSData;

    let Some(main_thread) = MainThreadMarker::new() else { return };
    let Some(image) = NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(&look.png())) else {
        return;
    };
    // SAFETY: the one demand is that the image may not be nil, and it is not.
    unsafe { NSApplication::sharedApplication(main_thread).setApplicationIconImage(Some(&image)) };
}

/// The title bar and, on Windows, the taskbar, which has an icon of its own.
#[cfg(not(any(target_os = "macos", target_arch = "wasm32")))]
pub(super) fn show(look: &Look, ctx: &egui::Context, _frame: &eframe::Frame) {
    let icon = look.data();
    #[cfg(target_os = "windows")]
    if let Some(window) = _frame.winit_window() {
        use winit::platform::windows::WindowExtWindows;
        window.set_taskbar_icon(winit::window::Icon::from_rgba(icon.rgba.clone(), icon.width, icon.height).ok());
    }
    ctx.send_viewport_cmd(egui::ViewportCommand::Icon(Some(std::sync::Arc::new(icon))));
}

/// The browser's tab. A page that keeps its old icon is no trouble worth telling of.
#[cfg(target_arch = "wasm32")]
pub(super) fn show(look: &Look, _ctx: &egui::Context, _frame: &eframe::Frame) {
    let _ = crate::web::set_icon(&look.png());
}
