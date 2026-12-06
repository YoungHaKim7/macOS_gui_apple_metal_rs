use metal_cpp_rs::quartz_core::CGSize;

/// A rectangle (matches NSRect / CGRect layout).
#[repr(C)]
#[derive(Copy, Clone, Debug, Default)]
pub struct NSRect {
    pub origin: NSPoint,
    pub size: CGSize,
}

/// A 2D point (matches NSPoint / CGPoint layout).
#[repr(C)]
#[derive(Copy, Clone, Debug, Default)]
pub struct NSPoint {
    pub x: f64,
    pub y: f64,
}
