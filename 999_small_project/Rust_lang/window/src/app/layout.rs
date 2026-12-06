// ---------------------------------------------------------------------------
// Geometry types mirroring AppKit's `NSPoint` / `NSRect` (`CGGeometry.h`
// layout; `CGFloat` is `double` on 64-bit Apple platforms).
// ---------------------------------------------------------------------------

use metal_cpp_rs::quartz_core::CGSize;

/// A 2D point (matches NSPoint / CGPoint layout).
#[repr(C)]
#[derive(Copy, Clone, Debug, Default)]
pub struct NSPoint {
    pub x: f64,
    pub y: f64,
}

/// A rectangle (matches NSRect / CGRect layout).
#[repr(C)]
#[derive(Copy, Clone, Debug, Default)]
pub struct NSRect {
    pub origin: NSPoint,
    pub size: CGSize,
}

impl NSRect {
    /// `NSMakeRect(x, y, w, h)`.
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> NSRect {
        NSRect {
            origin: NSPoint { x, y },
            size: CGSize::Make(width, height),
        }
    }
}
