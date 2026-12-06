pub use metal_cpp_rs::objc_abi::Raw;

/// Registers an Objective-C selector from a NUL-terminated string literal
/// (the crate's `sel!` macro is `pub(crate)`, so the pattern is replicated
/// here against the public ABI; selectors are interned by the runtime).
fn ns_sel(name: &'static CStr) -> Sel {
    unsafe { Sel::from_cstr(name) }
}
/// Declares a typed wrapper over an Objective-C class — a hand-rolled copy
/// of the crate's `objc_class!` macro (which is `pub(crate)`).
macro_rules! appkit_class {
    ($(#[$m:meta])* $name:ident : $cls:literal;) => {
        $(#[$m])*
        #[repr(transparent)]
        #[derive(Clone, Copy)]
        pub struct $name(Raw);

        impl Obj for $name {
            fn from_raw(ptr: Raw) -> Self {
                $name(ptr)
            }
            fn as_raw(&self) -> Raw {
                self.0
            }
            unsafe fn class_ptr() -> Class {
                Class::from_cstr(CStr::from_bytes_with_nul(concat!($cls, "\0").as_bytes()).unwrap())
            }
        }

        impl $name {
            /// `+[Cls alloc]` — owning (+1), uninitialized object.
            #[allow(dead_code)]
            pub unsafe fn alloc() -> Strong<Self> {
                Strong::from_transfer(metal_cpp_rs::objc_abi::alloc_raw(Self::class_ptr()))
            }
            /// The Objective-C `Class` object.
            #[allow(dead_code)]
            pub fn class() -> Class {
                unsafe { Self::class_ptr() }
            }
        }

        impl std::fmt::Debug for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{}({:p})", stringify!($name), self.0)
            }
        }
    };
}
