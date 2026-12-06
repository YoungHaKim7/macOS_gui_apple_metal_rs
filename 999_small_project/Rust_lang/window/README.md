# 00 - Window

A minimal macOS window with a Metal layer attached, built directly on the
Objective-C ABI via
[`metal-cpp-rs`](https://github.com/YoungHaKim7/metal-cpp-rs) (rev `8e0cf87`).
The first render pass clears the drawable red every frame; ESC or the close
button quits.

## Build and run

```bash
cargo run --release
```

macOS only — the code links the Metal, AppKit and QuartzCore frameworks.

## Result

```
Metal device: Apple M1
```

(the default GPU of the machine, then an 800x600 red window)

## Module map (divide and conquer)

| File | Responsibility |
| --- | --- |
| `src/main.rs` | Entry point: build `App`, print the GPU name, run the render loop |
| `src/app/mod.rs` | `App` — owns the long-lived objects, event loop, frame timing |
| `src/app/macros.rs` | `appkit_class!` macro + `ns_sel` — ObjC binding infrastructure |
| `src/app/appkit.rs` | Hand-written AppKit bindings: `NSApplication`, `NSWindow`, `NSView`, `NSEvent`, `NSDate` + constants |
| `src/app/window.rs` | Window + `CAMetalLayer` construction (layer hosting, scale, drawable size) |
| `src/app/frame.rs` | `Frame` context + `render_frame` (clear-to-red render pass) |
| `src/app/layout.rs` | Geometry: `NSPoint`, `NSRect` |

Dependency direction: `main → mod → {window, appkit, frame, layout} → macros`.
`macros.rs` is self-contained (absolute paths inside the macro), so any module
can call `appkit_class!` without imports — it only must be declared *first*
(`#[macro_use]` is textually scoped).

## Notes

- Selector names must match Objective-C **verbatim** — there is no compiler
  check. e.g. `NSEvent`'s property is `type` (not `eventType`, which is only
  the *enum* name); sending a wrong selector raises an NSException, which
  aborts the process with `Rust cannot catch foreign exceptions`.
- The event loop is pumped by hand (`nextEventMatchingMask:untilDate:inMode:dequeue:`),
  so `finishLaunching` must be sent explicitly or the window never becomes key.
- The programmatic window owns a single `alloc` reference; `releasedWhenClosed`
  is turned off so AppKit does not release a reference it does not own.
- One `autoreleasepool` per frame drains all autoreleased ObjC objects
  (command buffers, drawables, events).
