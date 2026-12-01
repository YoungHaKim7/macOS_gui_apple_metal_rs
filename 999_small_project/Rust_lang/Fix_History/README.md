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
