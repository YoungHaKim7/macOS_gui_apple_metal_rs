// ---------------------------------------------------------------------------
// Objective-C binding infrastructure.
//
// `metal-cpp-rs` keeps its `objc_class!` / `sel!` macros `pub(crate)`, so this
// crate replicates the pattern against the public ABI. Everything the macro
// needs is written as an absolute path (`metal_cpp_rs::…`, `std::…`), which
// makes the expansion independent of what happens to be in scope at the call
// site — a module can invoke `appkit_class!` with zero imports.
//
// NOTE: `#[macro_use] pub mod macros;` must stay *first* in `mod.rs`:
// `macro_rules!` is textually scoped, so modules declared above it cannot see
// the macro.
// ---------------------------------------------------------------------------

use std::ffi::CStr;

use metal_cpp_rs::objc_abi::Sel;

/// Registers an Objective-C selector from a NUL-terminated string literal.
/// Selectors are interned by the runtime, so repeated registration is cheap.
///
/// (The crate's `sel!` macro is `pub(crate)`; the pattern is replicated here
/// against the public ABI.)
pub(crate) fn ns_sel(name: &'static CStr) -> Sel {
    unsafe { Sel::from_cstr(name) }
}

/// Declares a typed wrapper over an Objective-C class — a hand-rolled copy of
/// the crate's `objc_class!` macro (which is `pub(crate)`).
macro_rules! appkit_class {
    ($(#[$m:meta])* $name:ident : $cls:literal;) => {
        $(#[$m])*
        #[repr(transparent)]
        #[derive(Clone, Copy)]
        pub struct $name(metal_cpp_rs::objc_abi::Raw);

        impl metal_cpp_rs::objc_abi::Obj for $name {
            fn from_raw(ptr: metal_cpp_rs::objc_abi::Raw) -> Self {
                $name(ptr)
            }
            fn as_raw(&self) -> metal_cpp_rs::objc_abi::Raw {
                self.0
            }
            unsafe fn class_ptr() -> metal_cpp_rs::objc_abi::Class {
                unsafe {
                    metal_cpp_rs::objc_abi::Class::from_cstr(
                        std::ffi::CStr::from_bytes_with_nul(concat!($cls, "\0").as_bytes())
                            .expect("class-name literal must not contain interior NUL"),
                    )
                }
            }
        }

        impl $name {
            /// `+[Cls alloc]` — owning (+1), uninitialized object.
            #[allow(dead_code)]
            pub unsafe fn alloc() -> metal_cpp_rs::objc_abi::Strong<Self> {
                unsafe {
                    metal_cpp_rs::objc_abi::Strong::from_transfer(
                        metal_cpp_rs::objc_abi::alloc_raw(Self::class_ptr()),
                    )
                }
            }
            /// The Objective-C `Class` object.
            #[allow(dead_code)]
            pub fn class() -> metal_cpp_rs::objc_abi::Class {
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
