# (261201)list-continuation line beginning with >16-byte, which Markdown reads as a blockquote. Rephrasing it:

- Reading `blocks.rs` in full to fix the lints turned up more than style issues. The clippy items are real but small:

- three transmutes of a function pointer to `*const c_void` that should be plain as casts;
  - three `mem::forget(self)` calls on a type with no Drop — no-ops;
  - `block_release`, a public function that releases a raw pointer, not marked unsafe.
  - The larger finding is a genuine memory-safety hole in the block ABI: the copy helper hands the boxed closure from the stack block to the heap copy without invalidating the original. If the runtime ever copies the same block twice (passing one Block to two APIs does exactly that), both heap copies end up owning the same `Box`, and each disposes it — a double free. ObjC's own blocks don't have this problem because each copy clones its captures. Since a Rust `FnMut` can't be cloned in general, the safe behaviour is: the first copy takes the closure, any later copy is inert.

- Two more in `foundation.rs`. For to_string, the proper fix is to implement Display and drop the inherent method — every existing `nsstring.to_string()` call keeps working through `ToString`. For `from_str`, the name is used throughout the crate and examples and it's deliberately a constructor (it returns an owned `Strong`), so it stays, with the lint allowed and the reason recorded.

- I over-complicated that: a separate lossy accessor isn't needed, just the Display impl. Correcting my own edit, and checking the file builds with the import it needs:

