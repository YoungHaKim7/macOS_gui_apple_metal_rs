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

/// HID key code for Escape.
pub const KEY_ESC: u16 = 53;

/// NSEvent type constants (subset).
const EVENT_KEY_DOWN: u64 = 10;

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
        Strong::from_retain(send::<Raw>(
            NSApplication::class_ptr().ptr(),
            ns_sel(c"sharedApplication"),
        ))
    }

    /// `-[NSApplication setActivationPolicy:]`
    ///
    /// # Safety
    /// Calls into the Objective-C runtime.
    pub unsafe fn setActivationPolicy(&self, policy: i64) {
        send1::<i64, ()>(self.as_raw(), ns_sel(c"setActivationPolicy:"), policy);
    }

    /// `-[NSApplication finishLaunching]` — completes AppKit start-up.
    /// `App::run` pumps the event loop by hand instead of calling
    /// `-[NSApplication run]`, so this must be sent explicitly before any
    /// activation request, or windows never become key.
    ///
    /// # Safety
    /// Calls into the Objective-C runtime.
    pub unsafe fn finishLaunching(&self) {
        send::<()>(self.as_raw(), ns_sel(c"finishLaunching"));
    }

    /// `-[NSApplication activateIgnoringOtherApps:]`
    ///
    /// # Safety
    /// Calls into the Objective-C runtime.
    pub unsafe fn activateIgnoringOtherApps(&self, flag: bool) {
        send1::<ObjBOOL, ()>(
            self.as_raw(),
            ns_sel(c"activateIgnoringOtherApps:"),
            bool_arg(flag),
        );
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

    /// `-[NSApplication sendEvent:]`
    ///
    /// # Safety
    /// Calls into the Objective-C runtime.
    pub unsafe fn sendEvent(&self, event: Ref<NSEvent>) {
        send1::<Raw, ()>(self.as_raw(), ns_sel(c"sendEvent:"), event.as_raw());
    }

    /// `-[NSApplication terminate:]`
    ///
    /// # Safety
    /// Calls into the Objective-C runtime.
    pub unsafe fn terminate(&self, sender: Raw) {
        send1::<Raw, ()>(self.as_raw(), ns_sel(c"terminate:"), sender);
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
