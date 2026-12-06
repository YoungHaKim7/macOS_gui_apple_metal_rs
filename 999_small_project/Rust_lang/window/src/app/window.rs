// ---------------------------------------------------------------------------
// The window subsystem: builds the `NSWindow` and attaches a `CAMetalLayer`
// to its content view (layer-hosting), sized for the display scale.
//
// Split out of `App::new` so that `mod.rs` only orchestrates; the ordering
// constraints documented below are AppKit's, not ours.
// ---------------------------------------------------------------------------

use metal_cpp_rs::{
    foundation::NSString,
    metal::{MTLDevice, MTLPixelFormat},
    objc_abi::{Obj, Raw, Ref, Strong, send1},
    quartz_core::{CAMetalLayer, CGSize},
};

use super::appkit::{NSWindow, WINDOW_BACKING_BUFFERED, WINDOW_STYLE_DEFAULT};
use super::layout::NSRect;
use super::macros::ns_sel;

/// `-contentsScale` on a `CALayer` (`CAMetalLayer` inherits it) — keep the
/// layer's backing resolution in sync with the display scale.
///
/// # Safety
/// Calls into the Objective-C runtime.
unsafe fn set_layer_contents_scale(layer: Raw, scale: f64) {
    unsafe { send1::<f64, ()>(layer, ns_sel(c"setContentsScale:"), scale) }
}

/// Creates the window: titled, closable, resizable, buffered backing.
///
/// # Safety
/// Calls into the Objective-C runtime.
pub(super) unsafe fn create_window(title: &str, width: f64, height: f64) -> Strong<NSWindow> {
    unsafe {
        let rect = NSRect::new(0.0, 0.0, width, height);
        let window = NSWindow::init_with_content_rect(
            NSWindow::alloc(),
            rect,
            WINDOW_STYLE_DEFAULT,
            WINDOW_BACKING_BUFFERED,
            false,
        );
        // The `Strong` owns the single +1 of alloc/init; a programmatically
        // created window defaults to `releasedWhenClosed = YES`, which
        // would make AppKit release a reference it does not own.
        window.setReleasedWhenClosed(false);
        window.setTitle(NSString::from_str(title).as_ref());
        window
    }
}

/// Creates the Metal layer, hosts it in the window's content view, and sizes
/// it to the view's bounds at the display's scale factor.
///
/// Layer-hosting order matters: AppKit documents assigning the layer first,
/// then turning on layer backing.
///
/// # Safety
/// Calls into the Objective-C runtime.
pub(super) unsafe fn attach_metal_layer(
    window: &NSWindow,
    device: Ref<MTLDevice>,
) -> Strong<CAMetalLayer> {
    unsafe {
        // CAMetalLayer — the swapchain: BGRA8Unorm, framebuffer-only, triple
        // buffered.
        let layer = CAMetalLayer::layer();
        layer.setDevice(device);
        layer.setPixelFormat(MTLPixelFormat::PixelFormatBGRA8Unorm);
        layer.setFramebufferOnly(true);
        layer.setMaximumDrawableCount(3);

        // Layer-hosting view: assign the layer first, then turn on layer
        // backing (the order AppKit documents).
        let content = window.contentView();
        content.setLayer(layer.as_ref().as_raw());
        content.setWantsLayer(true);

        let bounds = content.bounds();
        let scale = window.backingScaleFactor().max(1.0);
        set_layer_contents_scale(layer.as_ref().as_raw(), scale);
        layer.setDrawableSize(CGSize::Make(
            bounds.size.width * scale,
            bounds.size.height * scale,
        ));
        layer
    }
}
