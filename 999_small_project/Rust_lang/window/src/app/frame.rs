// ---------------------------------------------------------------------------
// Types
// ---------------------------------------------------------------------------

use metal_cpp_rs::{
    metal::{
        MTLClearColor, MTLCommandQueue, MTLDevice, MTLLoadAction, MTLRenderPassDescriptor,
        MTLStoreAction,
    },
    objc_abi::Ref,
    quartz_core::CAMetalDrawable,
};

/// Per-frame context handed to the render closure.
pub struct Frame {
    /// The Metal device.
    pub device: Ref<MTLDevice>,
    /// The command queue (call `.commandBuffer()` to get a fresh buffer).
    pub queue: Ref<MTLCommandQueue>,
    /// The current drawable to render into. Get its texture via
    /// `drawable.texture()`.
    pub drawable: Ref<CAMetalDrawable>,
    /// Drawable width in pixels (already multiplied by backing scale).
    pub width: u32,
    /// Drawable height in pixels.
    pub height: u32,
    /// Seconds since the app started — useful for animation.
    pub time: f32,
    /// Seconds since the previous frame (clamped to 0.1).
    pub dt: f32,
}

/// `-contentsScale` on a `CALayer` (`CAMetalLayer` inherits it) — keep the
/// layer's backing resolution in sync with the display scale.
///
/// # Safety
/// Calls into the Objective-C runtime.
unsafe fn set_layer_contents_scale(layer: Raw, scale: f64) {
    send1::<f64, ()>(layer, ns_sel(c"setContentsScale:"), scale);
}

/// Per-frame callback: build a render pass that clears to red, then commit.
pub(crate) fn render_frame(frame: &Frame) {
    unsafe {
        // 1. Get the drawable's texture — this is what we render into.
        //    The drawable is a `CAMetalDrawable`; its `texture` method
        //    returns the `MTLTexture` we attach to the render pass.
        let texture = frame.drawable.texture();

        // 2. Create a render pass descriptor. This describes: what textures
        //    we render into, how to clear them, what to do with the result.
        let render_pass = MTLRenderPassDescriptor::renderPassDescriptor();
        let color0 = render_pass.colorAttachments().objectAtIndexedSubscript(0);
        let attachment = color0.as_attachment();
        attachment.setTexture(texture);
        attachment.setLoadAction(MTLLoadAction::LoadActionClear);
        attachment.setStoreAction(MTLStoreAction::StoreActionStore);
        // Solid red clear color: (r=1, g=0, b=0, a=1).
        color0.setClearColor(MTLClearColor::Make(1.0, 0.0, 0.0, 1.0));

        // 3. Create a command buffer from the queue. All GPU work is
        //    encoded into a command buffer, then submitted to the queue.
        let command_buffer = frame.queue.commandBuffer();

        // 4. Get a render command encoder from the buffer. The encoder
        //    records draw commands into the command buffer.
        let encoder = command_buffer.renderCommandEncoder(render_pass.as_ref());

        // No draw commands yet — we're just clearing. End encoding so the
        // command buffer can be submitted.
        encoder.endEncoding();

        // 5. Present the drawable to the screen when the command buffer
        //    finishes executing, then commit.
        command_buffer.presentDrawable(frame.drawable.as_raw());

        command_buffer.commit();
    }
}
