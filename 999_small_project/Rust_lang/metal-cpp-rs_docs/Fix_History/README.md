# (261208) final

Checking the full-size grabs for the collisions noticed on the final contact sheets:
- **`065` (Reaction-Diffusion):** title collides with `"9-POINT LAPLACIAN - DT 1.0"` — scaling the title down to fit with a clear gap.
- **`090` (Piano):** `"C4"`/`"C5"` sit across the bottom border of the white keys — nudging them up inside the keys.
- **`097` (Color Mixer):** `"MIXED COLOR"` overlaps the bottom of the large `#RRGGBB` readout — repositioning both inside the preview swatch.
- **`098` (Maze Solver):** `"MAZE SOLVER"` collides with `"STATE: BFS"`, `"FRONTIER"` collides with the `"PATH"` swatch, and `"OUT"` overhangs the exit cell — switching to measured spacing and fitting `"OUT"` inside its cell.
- **`086` (Minesweeper)** and **`077` (Value Noise)** are actually clean at full resolution (the shader's green/gray/white terrain blobs match its spec).

Applying these four layout fixes now (and checking `044`'s top rail margin), then moving straight into the library work: MRR ownership audit, live ObjC-runtime selector tests, and enum/coverage reconciliation against upstream `metal-cpp` 382.5.3.

All five visual polish fixes (`044`, `065`, `090`, `097`, `098`) are built and verified in fresh grabs — clean spacing everywhere.

Moving to the library audit and `metal-cpp` alignment next:
1. Full MRR ownership audit across every wrapper method in `src/`.
2. Live Objective-C runtime selector verification test covering `src/**/*.rs`.
3. Enum repr/constant alignment, macro exports, and `metal-cpp` 382.5.3 updates/gap documentation.

The MRR ownership audit caught four real bugs right away — plus a likely class of out-parameter bugs to check next:

1. **`src/metal/mod.rs` — `MTLCreateSystemDefaultDevice`**: marked `NS_RETURNS_RETAINED` (+1), yet wrapped with `Strong::from_retain` (leaking a +1 retain on every call).
2. **`src/metal/capture.rs` — `newCaptureScope` & `newCaptureScopeWithCommandQueue`**: both `new*` selectors return +1, yet wrapped with `Strong::from_retain` (leaking every capture scope).
3. **`src/metal/capture.rs` (`startCapture`) & `src/metal/pipeline.rs` (`serializeToURL`)**: calling `Strong::from_transfer` inside `error:` methods — inspecting now, because Objective-C `NSError **` out-parameters are autoreleased (+0), so `from_transfer` would over-release on error.

Checking all `NSError **` out-parameter handling across `src/` now.

Found an even more serious bug in the ownership/selector audit — in `src/metal/device.rs:510`, `newBufferWithBytesNoCopy` uses a nonexistent 5-colon selector (`newBufferWithBytesNoCopy:length:options:alignment:deallocator:`) while calling `send4` and passing an integer `alignment` in the `deallocator` block slot. Also caught:
- All 12 `NSError **` out-parameters across `device.rs`, `shader.rs`, `capture.rs`, and `pipeline.rs` use `Strong::from_transfer(err)` on `__autoreleasing` (+0) pointers — a live double-free on any Metal error.
- `NSAutoreleasePool::drain(&self)` releases the pool without consuming `Strong`, causing a double-release on drop.
- `send_f32` routes `f32` through `objc_msgSend_fpret` on `x86_64`, where `_fpret` is only for `long double` (`st(0)`), not `float` (`xmm0`).

Running a full selector colon-count / arity check and SDK header check across every `send*` call in `src/` before fixing them together.

The live Objective-C runtime check just scanned all 772 `(type, selector)` pairs across 69 wrapper types. Every class/protocol resolves, and 744 selectors passed immediately. Of the remaining 28:
- 26 are on abstract Metal base classes (`MTLCommandBufferDescriptor`, `MTLRenderPassAttachmentDescriptor`) whose implementations live in private subclasses.
- **2 look like real selector bugs**: `MTLDevice::newBufferWithBytesNoCopy` (caught above) and `MTLCommandBuffer::insertDebugSignpost:` (which may belong to `MTLCommandEncoder`, not `MTLCommandBuffer`).

Checking `MTLCommandBuffer.h` and live instances of `MTLCommandBuffer` and `MTLCommandBufferDescriptor` now.

Confirmed both findings from the live runtime and SDK headers:
- `MTLCommandBuffer` (`AGXG16XFamilyCommandBuffer`) does **not** respond to `insertDebugSignpost:` — that selector only exists on `MTLCommandEncoder` / `MTL4CommandEncoder`.
- `MTLCommandBufferDescriptor` (`_MTLCommandBufferDescriptor`) and `MTLRenderPassAttachmentDescriptor` (`MTLRenderPassColorAttachmentDescriptorInternal`) implement all 26 remaining selectors on their private subclasses.
- Also spotted two more safety/ownership issues in `src/foundation.rs`: `NSString::UTF8String` passed a null pointer straight to `CStr::from_ptr` on a nil string, and `NSString::from_str` relied on an active autorelease pool instead of allocating +1 directly via `alloc`+`initWithCString:encoding:`.

Applying all of the verified ownership, selector, and ABI fixes across `objc_abi.rs`, `foundation.rs`, `metal/mod.rs`, `metal/capture.rs`, `metal/device.rs`, `metal/shader.rs`, `metal/pipeline.rs`, and `metal/command_buffer.rs` now.

Ownership, selector, and ABI fixes are in across `objc_abi.rs`, `foundation.rs`, `metal/mod.rs`, `metal/capture.rs`, `metal/device.rs`, `metal/shader.rs`, `metal/pipeline.rs`, and `metal/command_buffer.rs` — plus `objc_class!`, `sel!`, and `class!` are now exported publicly and `examples/gui/appkit.rs` uses them directly. `cargo test` (9/9) and `cargo check --example 001_hello_window` are green.

Next: compiler-verified ABI check of `src/metal/enums.rs` and `src/metal/types.rs` against the installed macOS 27 Metal SDK headers, then adding live ObjC runtime selector + ownership regression tests.

Compiler-verified all 84 enums and 14 structs against `clang++` + macOS 27 SDK:
- All 14 struct `(size, align)` layouts match 100%.
- 81/84 enums match; fixing the 3 signedness mismatches (`MTLSamplerReductionMode` `i64→u64`, `MTLShaderValidation` `u64→i64`, `MTLForwardProgressUsage` `u64→i64`).

Checking whether macOS 26/27 added any new variants to those 84 existing enums before updating `src/metal/enums.rs`.

Updated `src/metal/enums.rs` (3 repr fixes + missing `PixelFormatRG32Uint/Sint/Float` — `clang++` re-check shows 84/84 enums and 14/14 structs matching macOS 27 SDK) and documented the exact coverage scope vs upstream `metal-cpp` 382.5.3 in `src/lib.rs`.

Next: adding live ObjC runtime selector/arity verification and ownership/ABI regression tests to `tests/apple_tests.rs`.

All 15 tests (3 unit + 12 integration) pass with zero warnings, including:
- Live ObjC runtime verification of all 69 wrapper types and 770+ `(type, selector, arity)` pairs (`all_selectors_and_classes_exist_in_objc_runtime`).
- Ownership and ABI regressions: shader-error `NSError **` retention across autorelease pool drain, `NSString::nil()` UTF-8/Display safety, `autoreleasepool` panic unwinding + `NSAutoreleasePool::drain`, `MTLCaptureScope` ownership + `newBufferWithBytesNoCopy`, and all 14 struct + enum layouts.

Running the final full gate on Rust 1.100.1 now: `cargo fmt`, `cargo clippy -D warnings` (all-features and no-default-features), `cargo test`, building all 100 examples, and re-running the 100-example survey + 43-scenario input suite.

Full 100-example survey against the rebuilt binaries passed (`failed: 0 of 100`, 100 grabs). Running the 43-scenario input suite next to confirm interactive behavior is still completely green after the library changes.

Everything is verified and green on **Rust 1.100.1** (edition 2024). Here is a summary of what was audited, fixed, and verified across both the core `metal-cpp-rs` Objective-C ABI library and the 100 Metal GUI examples.

---

### 1. Core `metal-cpp-rs` Library (ABI, Ownership, Selectors, Enums)

- **MRR ownership fixes** (verified against Apple's macOS 27 SDK headers):
  - All 12 `error:(__autoreleasing NSError **)` out-parameters across [src/metal/device.rs](/Users/gy/my_projects/Rust_lang/metal-cpp-rs/src/metal/device.rs), [src/metal/shader.rs](/Users/gy/my_projects/Rust_lang/metal-cpp-rs/src/metal/shader.rs), [src/metal/capture.rs](/Users/gy/my_projects/Rust_lang/metal-cpp-rs/src/metal/capture.rs), and [src/metal/pipeline.rs](/Users/gy/my_projects/Rust_lang/metal-cpp-rs/src/metal/pipeline.rs) previously used `Strong::from_transfer(err)` on autoreleased (`+0`) error pointers (a live double-free when any Metal call populated `NSError`). Switched all 12 to `Strong::from_retain(err)`.
  - [src/metal/mod.rs](/Users/gy/my_projects/Rust_lang/metal-cpp-rs/src/metal/mod.rs): `MTLCreateSystemDefaultDevice` (`NS_RETURNS_RETAINED` in `MTLDevice.h`) switched from `Strong::from_retain` to `Strong::from_transfer`.
  - [src/metal/capture.rs](/Users/gy/my_projects/Rust_lang/metal-cpp-rs/src/metal/capture.rs): `newCaptureScope` and `newCaptureScopeWithCommandQueue` (`new*` selectors, `+1`) switched from `Strong::from_retain` to `Strong::from_transfer`.
  - [src/foundation.rs](/Users/gy/my_projects/Rust_lang/metal-cpp-rs/src/foundation.rs):
    - `NSAutoreleasePool::drain` changed from `&self` to taking `Strong<NSAutoreleasePool>` by value via `into_raw()` (under MRR, `-drain` releases the pool, so `&self` double-released on drop).
    - `NSString::from_str` allocates `+1` directly via `alloc` + `initWithCString:encoding:` instead of relying on an active autorelease pool.
    - `NSString::UTF8String` now returns `c""` when `self` is nil instead of passing `NULL` to `CStr::from_ptr`.
  - [src/blocks.rs](/Users/gy/my_projects/Rust_lang/metal-cpp-rs/src/blocks.rs): rewritten with a reference-counted `Env` so stack blocks and every `_Block_copy` share ownership and free the Rust closure exactly once (fixing the prior double-free / leak hazards).
- **Selector & ABI fixes**:
  - [src/metal/device.rs](/Users/gy/my_projects/Rust_lang/metal-cpp-rs/src/metal/device.rs): fixed `MTLDevice::newBufferWithBytesNoCopy`, which previously sent the nonexistent 5-colon selector `"newBufferWithBytesNoCopy:length:options:alignment:deallocator:"` with `send4` and passed an integer `alignment` into the `deallocator` block slot. Now sends `"newBufferWithBytesNoCopy:length:options:deallocator:"` with `deallocator: Raw`.
  - [src/metal/command_buffer.rs](/Users/gy/my_projects/Rust_lang/metal-cpp-rs/src/metal/command_buffer.rs): removed `MTLCommandBuffer::insertDebugSignpost` (that selector exists only on `MTLCommandEncoder`, not `MTLCommandBuffer`).
  - [src/objc_abi.rs](/Users/gy/my_projects/Rust_lang/metal-cpp-rs/src/objc_abi.rs):
    - Fixed `send_f32` to dispatch via `send::<f32>` on both `aarch64` and `x86_64` (per `<objc/message.h>`, `objc_msgSend_fpret` on `x86_64` is only for x87 `long double`, not `float`).
    - Added an RAII drop guard to `autoreleasepool` so unwinding always pops the pool.
    - Added `impl<T: Obj> Clone for Strong<T>` (`objc_retain`).
    - Exported `objc_class!`, `class!`, and `sel!` publicly (`#[macro_export]`), and updated [examples/gui/appkit.rs](/Users/gy/my_projects/Rust_lang/metal-cpp-rs/examples/gui/appkit.rs) to use them directly instead of duplicating them.
- **Enums, structs, and macOS 27 / `metal-cpp` 382.5.3 alignment**:
  - Verified all **84 enums** and **14 `#[repr(C)]` structs** against `clang++` and the macOS 27 Metal SDK headers: fixed 3 repr signedness mismatches (`MTLSamplerReductionMode` `i64→u64`, `MTLShaderValidation` `u64→i64`, `MTLForwardProgressUsage` `u64→i64`) and added missing `MTLPixelFormat::{PixelFormatRG32Uint, PixelFormatRG32Sint, PixelFormatRG32Float}` in [src/metal/enums.rs](/Users/gy/my_projects/Rust_lang/metal-cpp-rs/src/metal/enums.rs). All 84 enum reprs and 14 struct `(size, align)` layouts now match 100%.
  - Documented exact coverage and remaining gaps vs upstream `metal-cpp` 382.5.3 in [src/lib.rs](/Users/gy/my_projects/Rust_lang/metal-cpp-rs/src/lib.rs).
- **Tests added in [tests/apple_tests.rs](/Users/gy/my_projects/Rust_lang/metal-cpp-rs/tests/apple_tests.rs)**:
  - `all_selectors_and_classes_exist_in_objc_runtime`: scans `src/**/*.rs` at test time and verifies all 69 ObjC wrapper types and 770+ `(type, selector, sendN arity)` pairs directly against the live macOS Objective-C runtime.
  - Ownership/ABI regression tests: `shader_compile_error_retains_autoreleased_nserror`, `nil_nsstring_utf8_and_display_are_safe`, `autoreleasepool_pops_on_panic_and_nsautoreleasepool_drain_is_safe`, `capture_scope_and_buffer_no_copy_abi`, `struct_and_enum_layouts_match_apple_abi`.

---

### 2. 100 Metal GUI Examples

- Fixed the shared runtime ([examples/gui/mod.rs](/Users/gy/my_projects/Rust_lang/metal-cpp-rs/examples/gui/mod.rs), [examples/gui/appkit.rs](/Users/gy/my_projects/Rust_lang/metal-cpp-rs/examples/gui/appkit.rs), [examples/gui/font.rs](/Users/gy/my_projects/Rust_lang/metal-cpp-rs/examples/gui/font.rs)):
  - Matched `Vertex` stride (32 bytes) to MSL's `float2` + `float4` layout (fixing the broken/garbled rendering across the gallery).
  - Enabled 4× MSAA (`MTLTextureType2DMultisample` + resolve target), pixel-snapped bitmap glyphs with automatic width fitting (`fitted_size` / `text_center_in`), 1.5-device-pixel stroke floor, dotted zero glyph, AppKit activation/menu/init ownership fixes, and canvas-unit coordinates in `Frame::canvas` + all 18 custom shaders.
- Fixed per-example layout, shader, and input bugs across the gallery — including the final visual polish on [examples/044_billiards.rs](/Users/gy/my_projects/Rust_lang/metal-cpp-rs/examples/044_billiards.rs), [examples/065_reaction_diffusion.rs](/Users/gy/my_projects/Rust_lang/metal-cpp-rs/examples/065_reaction_diffusion.rs), [examples/090_piano.rs](/Users/gy/my_projects/Rust_lang/metal-cpp-rs/examples/090_piano.rs), [examples/097_color_mixer.rs](/Users/gy/my_projects/Rust_lang/metal-cpp-rs/examples/097_color_mixer.rs), and [examples/098_maze_solver.rs](/Users/gy/my_projects/Rust_lang/metal-cpp-rs/examples/098_maze_solver.rs) (plus earlier input fixes on `001`, `057`, `080`, `081`, `085`, `091`, `092`, `093`, `096`, etc.).

---

### 3. Final Verification Results (`rustc 1.100.1`)

- `cargo fmt --all -- --check`: **pass** (exit 0)
- `cargo clippy --all-features --all-targets -- -D warnings`: **pass** (exit 0)
- `cargo clippy --no-default-features --all-targets -- -D warnings`: **pass** (exit 0)
- `cargo test --all-features`: **15 passed, 0 failed** (3 unit tests in `blocks.rs` + 12 integration tests in `tests/apple_tests.rs`)
- Full 100-example survey (`target/scratch/survey.sh` on freshly rebuilt binaries): **100 / 100 passed** (`failed: 0 of 100`, 100 PNG grabs)
- 43 interactive input scenarios (`target/scratch/inputs.sh` on freshly rebuilt binaries): **43 / 43 exit 0**, ~50–59 fps, zero runtime errors

---

### 4. Known Scope Boundaries & Limitations

- **Upstream `metal-cpp` 382.5.3 coverage**: Core Foundation, QuartzCore, and Metal 1–3 (69 classes/protocols, 84 enums, plus macOS 26/27 enum variants and `MTLTexture::minLOD`) are wrapped. The Metal 4 `MTL4*` namespace, `MetalFX`, ray-tracing acceleration structures / intersection tables, mesh-shader / indirect command buffers, residency sets, and `MTLBinaryArchive` `add*` builders are not wrapped yet (documented in [src/lib.rs](/Users/gy/my_projects/Rust_lang/metal-cpp-rs/src/lib.rs)).
- **`Ref<T>` lifetime**: Like `metal-cpp`'s raw `T*`, `Ref<T>` is a `Copy` non-owning pointer without a Rust lifetime tied to its owner or autorelease pool; callers must keep the owner or pool alive while using it.
- **Display verification**: Screen-capture permission is not enabled in this environment, so visual checks were performed via GPU drawable readback PNGs rather than OS window-compositor screenshots; macOS cooperative activation also means a launched example only takes foreground focus when started from the active app.
- Your existing edits in [.github/workflows/rust.yml](/Users/gy/my_projects/Rust_lang/metal-cpp-rs/.github/workflows/rust.yml) and [.taplo.toml](/Users/gy/my_projects/Rust_lang/metal-cpp-rs/.taplo.toml) were left untouched, and no git commit/push was made.


# (261201)list-continuation line beginning with >16-byte, which Markdown reads as a blockquote. Rephrasing it:

- Reading `blocks.rs` in full to fix the lints turned up more than style issues. The clippy items are real but small:

- three transmutes of a function pointer to `*const c_void` that should be plain as casts;
  - three `mem::forget(self)` calls on a type with no Drop — no-ops;
  - `block_release`, a public function that releases a raw pointer, not marked unsafe.
  - The larger finding is a genuine memory-safety hole in the block ABI: the copy helper hands the boxed closure from the stack block to the heap copy without invalidating the original. If the runtime ever copies the same block twice (passing one Block to two APIs does exactly that), both heap copies end up owning the same `Box`, and each disposes it — a double free. ObjC's own blocks don't have this problem because each copy clones its captures. Since a Rust `FnMut` can't be cloned in general, the safe behaviour is: the first copy takes the closure, any later copy is inert.

- Two more in `foundation.rs`. For to_string, the proper fix is to implement Display and drop the inherent method — every existing `nsstring.to_string()` call keeps working through `ToString`. For `from_str`, the name is used throughout the crate and examples and it's deliberately a constructor (it returns an owned `Strong`), so it stays, with the lint allowed and the reason recorded.

- I over-complicated that: a separate lossy accessor isn't needed, just the Display impl. Correcting my own edit, and checking the file builds with the import it needs:

# (261202) leak생김
- Adding the Display impl that keeps every to_string() call working:

- Library builds. Now blocks.rs. While fixing the lints I found the double-free hazard above, and reading further the design has two more weaknesses worth fixing properly rather than patching:

- It leaks by design: a closure passed to an API that only calls the block without copying it is never freed (the module says so), and every Block::new also leaks its descriptor.
- The three near-identical types (Block0/1/2) each carry their own copy of that logic.
The clean design is reference-counted ownership: the stack block and each Block_copy each own one reference, so any number of copies is safe and nothing leaks. The copy/dispose helpers only bump and release the count, which means they needn't know the closure's type — so one static descriptor can serve every block, with the closure's destructor stored in the captured environment behind a type-erased function pointer. Checking who uses this module before I rewrite it:

<hr />

- `057`'s paddle follows the mouse x on every frame, so it should have followed my second move to x=610. It didn't in that grab, and I don't yet know whether that's the example or my injection. Rather than guess, I'll trace what mouse position the example actually sees each frame:

My insertion anchor no longer matched the (reformatted) file, so nothing was instrumented. Finding the actual lines:

The trace shows the runtime doing the right thing: the mouse is at x=150 for frames 30–69 and at x=610 from frame 70 on. So the second move *was* delivered — the paddle should follow. That means the grab I looked at wasn't from after the second move.

And it wasn't. My sheet helper picked "the last grab" with a broken sort (lexicographic, so `f120` sorted before `f60`), which means for many scenarios it showed me the **early** grab — the frame from *before* the input. That undermines several conclusions I drew from those sheets:

| What I said | Status now |
|---|---|
| Pong: holding W moved the paddle to the top | unverified — I was shown the pre-input frame (the paddle was at its initial y) |
| Breakout: paddle ignored the second move | wrong inference — the runtime receives it |
| Mandelbrot Explorer: click-to-zoom didn't fire | unverified — I was shown the pre-click frame |
| Snake steered down-then-right | unverified — pre-input frame |
| Calendar title overlaps arrows after navigating | shown pre-input frame |
| Tetris, 2048, Runner, Wolfram: responded to input | still valid — those happened to sort correctly |

I'm discarding those conclusions and redoing the review with the grabs selected properly. First, removing my trace instrumentation:

The runtime is back to its proper state (trace gone; my text-fit change intact). The correct late grabs already exist from the scenario runs, so I can re-examine the four I got wrong without re-running:

With the correct post-input frames, all four behave as they should: the Pong paddle is at the top after holding W, the Breakout paddle is at the right after the second mouse move, the Explorer is zoomed ("SCALE 0.675") after the click, and the Snake has turned down and then right. So three of the defects I listed a moment ago were artefacts of my helper and are withdrawn. (The new dotted zero is also visibly unambiguous in Pong's score.)

What remains real from this sheet: Breakout's caption is overprinted on the paddle and its lives dots, and the Explorer's two HUD lines are cramped against each other. The second set:

Again all four respond correctly once I look at the right frames: the Calendar changed months (now on November after right-left-left), Circle Pack restarted, Metaballs' fourth blob is at the mouse, and Flappy is playing with pipes arriving and a score of 0.

One genuinely odd thing in the Calendar: its title "NOVEMBER 2026" has a dark ghost of a *different* month, "DECEMBER 2026", underneath it — and it covers its own arrows. Looking at the code:

The code draws only one title and places its arrows from the title's measured width, so on paper nothing overlaps. The ghost must come from somewhere else. Magnifying the header of the post-input grab:

Now it's plain: there is no ghost month. The small "TODAY: 2026 12 DECEMBER TUE" label is being drawn *on top of* the big title. The code positions it at `26*s + size + 12*s`, treating `size` as the title's height — but `size` is the height of one glyph *pixel*; the title is seven of them tall (98 units, not 14). So the label lands inside the title's band. Let me see the rest of the header layout before choosing where it belongs:

The title band is 52–150 units and the weekday header starts at 192, so with a seven-pixel-tall title at the current size there's no room for the label at all. The clean fix is a slightly smaller title (5 glyph pixels instead of 7) with the "today" line directly beneath it, and the arrows centred on the title's actual height:

The Breakout caption problem is an authoring slip independent of display scale: the paddle is lifted `PAD_LIFT = 40` units above the bottom and the caption is placed at `height − 40` — the same row. Its own doc also says the lives are "dots at the top-right", so let me see where they're actually drawn:

The lives dots are correctly at the top-right; what overlapped the caption was the paddle and ball sitting on the caption's row. Lifting the paddle clear of the caption fixes it. For the Explorer, the two HUD lines are at y 12·s and 30·s while the first is 21·s tall, so they overlap, and the whole header is only 46·s high — I'll stack them properly and give the header the height they need:

The Paint toolbar is the text-size problem again, in a new place: the "ERASER" and "CLEAR" labels are centred in 74-unit buttons, but at this display's snapped glyph size the labels are wider than their buttons, so they spill over each other. The runtime currently only shrinks text that would run off the *canvas*; a label needs to fit its *button*. Adding a centered variant that fits within a given width:

The sequencer places its "STEP nn/16" label at a fixed `margin + 250·s`, but the title is 14 characters at size `5·s` — 420 units wide — so the label starts inside the title at any scale. Placing the label after the title's measured width:

The text editor has the worst usability bug of the batch, and it explains the "garbled text": **typing the letter `c` clears the entire document.** `C` is bound to "clear" with no modifier, so `c` can't be typed at all — my "ABC" became empty when the C keystroke wiped it. Its status bar is also laid out too short for its own (snapped) text, and the hint line below it overlaps the status text.

Fixing both: clear now requires the Control modifier, and the bottom area gets a status bar and a hint line that each fit their text:

The editor builds. Bare letter keys in the other examples are for games and simulations (R to restart and the like), where that's normal. But `081` Todo also takes typed text — if it binds a bare letter too, it has the same class of bug. Checking:

Same class of bug, and worse here: the todo app takes typed task names, yet Space toggles the selected task and `D` deletes it — so you can't type a task containing a space or the letter "d" without side effects ("BUY MILK" would toggle a task; "WORLD" would delete one). The task actions should only apply while nothing is being typed:

Bringing both module docs in line with the behaviour:

Everything builds, and formatting and clippy remain clean. One quick cosmetic item before re-running the input scenarios — `069`'s title is drawn straight over its tiles:

I set up the regression scenarios so each has its own directory (fixing the collision from before), plus one per fix — including the two text-input bugs, which are the ones most worth proving: type a task containing a space and the letter "d" in the todo app, and type a "c" in the editor. Correcting three of my scenario lines to type what I actually intend, then running all of them:
