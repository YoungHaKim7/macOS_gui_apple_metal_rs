use std::time::Instant;

use metal_cpp_rs::{
    metal::{MTLCommandQueue, MTLDevice},
    objc_abi::Strong,
    quartz_core::CAMetalLayer,
};

mod appkit;
pub mod frame;
mod layout;
#[macro_use]
pub mod macros;

appkit_class!(
    /// `NSWindow` — a titled, closable, resizable window.
    NSWindow : "NSWindow";
);

/// A macOS window with a Metal layer attached.
pub struct App {
    device: Strong<MTLDevice>,
    queue: Strong<MTLCommandQueue>,
    layer: Strong<CAMetalLayer>,
    window: Strong<NSWindow>,
    ns_app: Strong<NSApplication>,
    started: Instant,
    last_frame: Instant,
    running: bool,
}

impl App {
    pub fn new(title: &str, width: f64, height: f64) -> App {
        // Load AppKit (and let metal-cpp-rs anchor QuartzCore + Metal) before
        // any Objective-C class lookup.
        appkit_force_link();
        metal_cpp_rs::quartz_core::quartz_core_force_link();

        unsafe {
            let device = MTLCreateSystemDefaultDevice();
            if device.is_nil() {
                panic!("MTLCreateSystemDefaultDevice() returned nil — Metal is unavailable");
            }
            let queue = device.newCommandQueue();
            if queue.is_nil() {
                panic!("newCommandQueue() returned nil");
            }

            // NSApplication
            let ns_app = NSApplication::sharedApplication();
            ns_app.setActivationPolicy(ACTIVATION_POLICY_REGULAR);
            // The event loop below is pumped by hand, so the start-up half of
            // AppKit has to be driven explicitly: until `finishLaunching` has
            // run, the window never becomes key and no keyboard input arrives.
            ns_app.finishLaunching();

            // CAMetalLayer
            let layer = CAMetalLayer::layer();
            layer.setDevice(device.as_ref());
            layer.setPixelFormat(MTLPixelFormat::PixelFormatBGRA8Unorm);
            layer.setFramebufferOnly(true);
            layer.setMaximumDrawableCount(3);

            // NSWindow
            let win_alloc = NSWindow::alloc();
            let rect = NSRect {
                origin: NSPoint { x: 0.0, y: 0.0 },
                size: CGSize::Make(width, height),
            };
            let window = NSWindow::init_with_content_rect(
                win_alloc,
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

            ns_app.activateIgnoringOtherApps(true);
            window.makeKeyAndOrderFront(std::ptr::null_mut());

            App {
                device,
                queue,
                layer,
                window,
                ns_app,
                started: Instant::now(),
                last_frame: Instant::now(),
                running: true,
            }
        }
    }

    /// The Metal device backing this app.
    pub fn device(&self) -> &Strong<MTLDevice> {
        &self.device
    }

    /// Run the event loop until ESC or the close button ends it. Calls `f`
    /// once per frame with a fresh [`Frame`].
    pub fn run<F: FnMut(&Frame)>(mut self, mut f: F) {
        while self.running {
            autoreleasepool(|| unsafe {
                self.pump_events();
                if !self.running {
                    return;
                }
                self.sync_size();
                // The owning drawable reference must outlive the frame
                // callback: `nextDrawable` hands back a +1 (`Strong`), and
                // releasing it before the render pass presents the drawable
                // would tear the swapchain image out from under the GPU.
                let drawable = self.layer.nextDrawable();
                if drawable.is_nil() {
                    return;
                }
                let now = Instant::now();
                let dt = now.duration_since(self.last_frame).as_secs_f32().min(0.1);
                self.last_frame = now;
                let (w, h) = self.drawable_size();
                let frame = Frame {
                    device: self.device.as_ref(),
                    queue: self.queue.as_ref(),
                    drawable: drawable.as_ref(),
                    width: w,
                    height: h,
                    time: self.started.elapsed().as_secs_f32(),
                    dt,
                };
                f(&frame);
            });
        }
        unsafe { self.ns_app.terminate(std::ptr::null_mut()) };
    }

    unsafe fn pump_events(&mut self) {
        let mode_ns = NSString::from_str("kCFRunLoopDefaultMode");
        // Block briefly for the next event, then drain everything pending.
        let mut until = NSDate::dateWithTimeIntervalSinceNow(1.0 / 120.0);
        loop {
            let event = self.ns_app.nextEventMatchingMask_untilDate_inMode_dequeue(
                NSUInteger::MAX,
                until.as_ref().as_raw(),
                mode_ns.as_ref().as_raw(),
                true,
            );
            if event.is_nil() {
                break;
            }
            if event.eventType() == EVENT_KEY_DOWN && event.keyCode() == KEY_ESC {
                self.running = false;
                break;
            }
            self.ns_app.sendEvent(event.as_ref());
            until = NSDate::distantPast();
        }
        if self.running {
            // Stop when the window is closed (not when merely miniaturized).
            self.running = self.window.isVisible() || self.window.isMiniaturized();
        }
    }

    unsafe fn sync_size(&mut self) {
        let content = self.window.contentView();
        let bounds = content.bounds();
        let scale = self.window.backingScaleFactor().max(1.0);
        self.layer.setDrawableSize(CGSize::Make(
            bounds.size.width * scale,
            bounds.size.height * scale,
        ));
    }

    unsafe fn drawable_size(&self) -> (u32, u32) {
        let size = self.layer.drawableSize();
        ((size.width as u32).max(1), (size.height as u32).max(1))
    }
}
