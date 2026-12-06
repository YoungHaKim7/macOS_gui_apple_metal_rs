// ---------------------------------------------------------------------------
// Hand-written AppKit / Foundation bindings.
//
// One section per class: constants, `NSApplication`, `NSWindow`, `NSView`,
// `NSEvent`, `NSDate`, then the force-link anchor. Every method is a verbatim
// Objective-C selector sent through the public `metal_cpp_rs::objc_abi`
// helpers (`send*`, `bool_arg`, `ns_sel`), following the same ownership
// conventions as `metal-cpp-rs` itself:
// - alloc/init-family results are owning (+1) -> `Strong::from_transfer`
// - autoreleased returns are +0               -> `Strong::from_retain`
// - property getters return non-owning views  -> `Ref<T>`
// ---------------------------------------------------------------------------

use metal_cpp_rs::{
    foundation::NSString,
    objc_abi::{
        NSUInteger, Obj, ObjBOOL, Raw, Ref, Strong, bool_arg, send, send_bool, send_stret, send1,
        send4,
    },
};

use super::layout::NSRect;
use super::macros::ns_sel;

// ---------------------------------------------------------------------------
// AppKit constants
// ---------------------------------------------------------------------------

/// NSApplicationActivationPolicyRegular
pub const ACTIVATION_POLICY_REGULAR: i64 = 0;

/// NSWindowStyleMask bits.
const WINDOW_STYLE_TITLED: u64 = 1;
const WINDOW_STYLE_CLOSABLE: u64 = 2;
const WINDOW_STYLE_MINIATURIZABLE: u64 = 4;
const WINDOW_STYLE_RESIZABLE: u64 = 8;
pub const WINDOW_STYLE_DEFAULT: u64 = WINDOW_STYLE_TITLED
    | WINDOW_STYLE_CLOSABLE
    | WINDOW_STYLE_MINIATURIZABLE
    | WINDOW_STYLE_RESIZABLE;

/// NSBackingStoreBuffered
pub const WINDOW_BACKING_BUFFERED: u64 = 2;

/// NSEvent type constants (subset).
pub const EVENT_KEY_DOWN: u64 = 10;

/// HID key code for Escape.
pub const KEY_ESC: u16 = 53;

// ---------------------------------------------------------------------------
// NSApplication
// ---------------------------------------------------------------------------

appkit_class!(
    /// `NSApplication` — the shared app object and its event loop plumbing.
    NSApplication : "NSApplication";
);

impl NSApplication {
    /// `+[NSApplication sharedApplication]` (autoreleased +0 → retained).
    ///
    /// # Safety
    /// Calls into the Objective-C runtime.
    pub unsafe fn sharedApplication() -> Strong<NSApplication> {
        unsafe {
            Strong::from_retain(send::<Raw>(
                NSApplication::class_ptr().ptr(),
                ns_sel(c"sharedApplication"),
            ))
        }
    }

    /// `-[NSApplication setActivationPolicy:]`
    ///
    /// # Safety
    /// Calls into the Objective-C runtime.
    pub unsafe fn setActivationPolicy(&self, policy: i64) {
        unsafe { send1::<i64, ()>(self.as_raw(), ns_sel(c"setActivationPolicy:"), policy) }
    }

    /// `-[NSApplication finishLaunching]` — completes AppKit start-up.
    /// `App::run` pumps the event loop by hand instead of calling
    /// `-[NSApplication run]`, so this must be sent explicitly before any
    /// activation request, or windows never become key.
    ///
    /// # Safety
    /// Calls into the Objective-C runtime.
    pub unsafe fn finishLaunching(&self) {
        unsafe { send::<()>(self.as_raw(), ns_sel(c"finishLaunching")) }
    }

    /// `-[NSApplication activateIgnoringOtherApps:]`
    ///
    /// # Safety
    /// Calls into the Objective-C runtime.
    pub unsafe fn activateIgnoringOtherApps(&self, flag: bool) {
        unsafe {
            send1::<ObjBOOL, ()>(
                self.as_raw(),
                ns_sel(c"activateIgnoringOtherApps:"),
                bool_arg(flag),
            )
        }
    }

    /// `-[NSApplication nextEventMatchingMask:untilDate:inMode:dequeue:]`
    /// (autoreleased +0 → retained; nil when nothing pending).
    ///
    /// # Safety
    /// Calls into the Objective-C runtime.
    pub unsafe fn nextEventMatchingMask_untilDate_inMode_dequeue(
        &self,
        mask: NSUInteger,
        until: Raw,
        mode: Raw,
        dequeue: bool,
    ) -> Strong<NSEvent> {
        unsafe {
            let ev = send4::<NSUInteger, Raw, Raw, ObjBOOL, Raw>(
                self.as_raw(),
                ns_sel(c"nextEventMatchingMask:untilDate:inMode:dequeue:"),
                mask,
                until,
                mode,
                bool_arg(dequeue),
            );
            Strong::from_retain(ev)
        }
    }

    /// `-[NSApplication sendEvent:]`
    ///
    /// # Safety
    /// Calls into the Objective-C runtime.
    pub unsafe fn sendEvent(&self, event: Ref<NSEvent>) {
        unsafe { send1::<Raw, ()>(self.as_raw(), ns_sel(c"sendEvent:"), event.as_raw()) }
    }

    /// `-[NSApplication terminate:]`
    ///
    /// # Safety
    /// Calls into the Objective-C runtime.
    pub unsafe fn terminate(&self, sender: Raw) {
        unsafe { send1::<Raw, ()>(self.as_raw(), ns_sel(c"terminate:"), sender) }
    }
}

// ---------------------------------------------------------------------------
// NSWindow
// ---------------------------------------------------------------------------

appkit_class!(
    /// `NSWindow` — a titled, closable, resizable window.
    NSWindow : "NSWindow";
);

impl NSWindow {
    /// `-[NSWindow initWithContentRect:styleMask:backing:defer:]` — consumes
    /// the `alloc` reference (+1) and hands it back as the initialized
    /// window's single owning reference.
    ///
    /// # Safety
    /// Calls into the Objective-C runtime.
    pub unsafe fn init_with_content_rect(
        alloc: Strong<NSWindow>,
        content_rect: NSRect,
        style_mask: u64,
        backing: u64,
        defer: bool,
    ) -> Strong<NSWindow> {
        unsafe {
            // `init…` consumes the alloc's +1 and returns the same object, so
            // detach the raw pointer first — dropping the `Strong` here would
            // release the window we are about to hand back.
            let raw = alloc.into_raw();
            let obj = send4::<NSRect, u64, u64, ObjBOOL, Raw>(
                raw,
                ns_sel(c"initWithContentRect:styleMask:backing:defer:"),
                content_rect,
                style_mask,
                backing,
                bool_arg(defer),
            );
            Strong::from_transfer(obj)
        }
    }

    /// `-[NSWindow setReleasedWhenClosed:]`
    ///
    /// # Safety
    /// Calls into the Objective-C runtime.
    pub unsafe fn setReleasedWhenClosed(&self, flag: bool) {
        unsafe {
            send1::<ObjBOOL, ()>(
                self.as_raw(),
                ns_sel(c"setReleasedWhenClosed:"),
                bool_arg(flag),
            )
        }
    }

    /// `-[NSWindow setTitle:]`
    ///
    /// # Safety
    /// Calls into the Objective-C runtime.
    pub unsafe fn setTitle(&self, title: Ref<NSString>) {
        unsafe { send1::<Raw, ()>(self.as_raw(), ns_sel(c"setTitle:"), title.as_raw()) }
    }

    /// `-[NSWindow contentView]` (non-owning view).
    ///
    /// # Safety
    /// Calls into the Objective-C runtime.
    pub unsafe fn contentView(&self) -> Ref<NSView> {
        unsafe { Ref::from_raw(send::<Raw>(self.as_raw(), ns_sel(c"contentView"))) }
    }

    /// `-[NSWindow backingScaleFactor]`
    ///
    /// # Safety
    /// Calls into the Objective-C runtime.
    pub unsafe fn backingScaleFactor(&self) -> f64 {
        unsafe { send::<f64>(self.as_raw(), ns_sel(c"backingScaleFactor")) }
    }

    /// `-[NSWindow makeKeyAndOrderFront:]`
    ///
    /// # Safety
    /// Calls into the Objective-C runtime.
    pub unsafe fn makeKeyAndOrderFront(&self, sender: Raw) {
        unsafe { send1::<Raw, ()>(self.as_raw(), ns_sel(c"makeKeyAndOrderFront:"), sender) }
    }

    /// `-[NSWindow isVisible]`
    ///
    /// # Safety
    /// Calls into the Objective-C runtime.
    pub unsafe fn isVisible(&self) -> bool {
        unsafe { send_bool(self.as_raw(), ns_sel(c"isVisible")) }
    }

    /// `-[NSWindow isMiniaturized]`
    ///
    /// # Safety
    /// Calls into the Objective-C runtime.
    pub unsafe fn isMiniaturized(&self) -> bool {
        unsafe { send_bool(self.as_raw(), ns_sel(c"isMiniaturized")) }
    }
}

// ---------------------------------------------------------------------------
// NSView
// ---------------------------------------------------------------------------

appkit_class!(
    /// `NSView` — the window's content view (layer-hosting here).
    NSView : "NSView";
);

impl NSView {
    /// `-[NSView setLayer:]` — takes a `CALayer*` (opaque `Raw`).
    ///
    /// # Safety
    /// Calls into the Objective-C runtime.
    pub unsafe fn setLayer(&self, layer: Raw) {
        unsafe { send1::<Raw, ()>(self.as_raw(), ns_sel(c"setLayer:"), layer) }
    }

    /// `-[NSView setWantsLayer:]`
    ///
    /// # Safety
    /// Calls into the Objective-C runtime.
    pub unsafe fn setWantsLayer(&self, wants: bool) {
        unsafe { send1::<ObjBOOL, ()>(self.as_raw(), ns_sel(c"setWantsLayer:"), bool_arg(wants)) }
    }

    /// `-[NSView bounds]` — 32-byte struct return (`send_stret` handles the
    /// x86_64 `objc_msgSend_stret` path; plain `objc_msgSend` on arm64).
    ///
    /// # Safety
    /// Calls into the Objective-C runtime.
    pub unsafe fn bounds(&self) -> NSRect {
        unsafe { send_stret::<NSRect>(self.as_raw(), ns_sel(c"bounds")) }
    }
}

// ---------------------------------------------------------------------------
// NSEvent
// ---------------------------------------------------------------------------

appkit_class!(
    /// `NSEvent` — an event pulled off the AppKit event queue.
    NSEvent : "NSEvent";
);

impl NSEvent {
    /// `-[NSEvent type]` (`NSEventType`, an `NSUInteger`).
    ///
    /// ⚠️ The Objective-C selector is `type` — there is no `eventType`
    /// selector on `NSEvent` (the enum is *named* `NSEventType`, the property
    /// is `type`). Sending `eventType` raises "unrecognized selector sent to
    /// instance", which aborts the process with "Rust cannot catch foreign
    /// exceptions". The wrapper is named `eventType` because `type` is a Rust
    /// keyword.
    ///
    /// # Safety
    /// Calls into the Objective-C runtime.
    pub unsafe fn eventType(&self) -> u64 {
        unsafe { send::<u64>(self.as_raw(), ns_sel(c"type")) }
    }

    /// `-[NSEvent keyCode]` (`unsigned short` / `UInt16`).
    ///
    /// # Safety
    /// Calls into the Objective-C runtime.
    pub unsafe fn keyCode(&self) -> u16 {
        unsafe { send::<u16>(self.as_raw(), ns_sel(c"keyCode")) }
    }
}

// ---------------------------------------------------------------------------
// NSDate
// ---------------------------------------------------------------------------

appkit_class!(
    /// `NSDate` — needed to give `nextEventMatchingMask:untilDate:` a timeout.
    NSDate : "NSDate";
);

impl NSDate {
    /// `+[NSDate dateWithTimeIntervalSinceNow:]` (autoreleased +0 → retained).
    ///
    /// # Safety
    /// Calls into the Objective-C runtime.
    pub unsafe fn dateWithTimeIntervalSinceNow(seconds: f64) -> Strong<NSDate> {
        unsafe {
            Strong::from_retain(send1::<f64, Raw>(
                NSDate::class_ptr().ptr(),
                ns_sel(c"dateWithTimeIntervalSinceNow:"),
                seconds,
            ))
        }
    }

    /// `+[NSDate distantPast]` (autoreleased +0 → retained) — never blocks.
    ///
    /// # Safety
    /// Calls into the Objective-C runtime.
    pub unsafe fn distantPast() -> Strong<NSDate> {
        unsafe {
            Strong::from_retain(send::<Raw>(
                NSDate::class_ptr().ptr(),
                ns_sel(c"distantPast"),
            ))
        }
    }
}

// ---------------------------------------------------------------------------
// Force-link the frameworks this crate talks to. Referencing a class symbol
// is the only stable anchor; it makes the linker emit `LC_LOAD_DYLIB` for
// AppKit (QuartzCore and Metal are anchored the same way inside
// `metal-cpp-rs` itself).
// ---------------------------------------------------------------------------

#[cfg_attr(target_vendor = "apple", link(name = "AppKit", kind = "framework"))]
unsafe extern "C" {
    #[link_name = "OBJC_CLASS_$_NSApplication"]
    static _NS_APPLICATION_CLASS: u8;
}

/// Keeps the `OBJC_CLASS_$_NSApplication` reference alive. Returns the
/// (opaque) address of the class symbol.
#[doc(hidden)]
pub fn appkit_force_link() -> usize {
    std::ptr::addr_of!(_NS_APPLICATION_CLASS) as usize
}
