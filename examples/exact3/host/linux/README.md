# Linux host

Experimental Exact3 port. [Coverage](coverage.csv) tracks what has landed.
The table specifies the intended interface, including boundaries still in Rust.
Names in the K column have the prefix `lx_`. Grouped method names use
the corresponding operation in the named module. Options have an explicit
presence bit so even node 0 and the largest u32 remain available.

| Rust API in host/linux | K interface | State and publication |
|---|---|---|
| lib modules answer, font, frame, host, keymap, keys, paint, remote, wayland and their reexports | corresponding groups below | names only |
| build.rs main | build_step, compile_font, bdf | K requests the font, indexes records and emits source. Cargo supplies file and environment operations |
| answer::Answer::give, Drop | answer, reply, reply_next, mail_slot, notify | one completion per call, mailbox holds encoded result until take |
| answer::Typed::give, Drop | answer | one completion or cancellation per field, host provides thread wake |
| font::SIZE, LINE, ASCENT, glyph, scale, width, wrap, pixels | font constants, glyph, scale, width, wrap, pixels | K owns immutable glyphs, UTF-8 cursor, break and line decisions |
| font::Measurer, StyledPlatform::measure | measure | engine lends runs, K publishes metrics |
| frame::Rect {x,y,w,h}, snap, intersect, is_empty, contains, inset | rect operations | signed pixel edges by value |
| frame::opaque, faded, Radii, SQUARE, inner | opaque, faded, inner | four ordered radius pairs, no retained borrow |
| frame::Clip {rect,round}, to, within | clip operations | rectangular bounds and optional rounded shape by value |
| frame::Picture, Frame {width,height,pixels}, new, bounds, pixel | frame operations | K draws into exclusive storage, caller holds published frame |
| Frame::fill, border, invert, text, picture, scaled, ppm | raster, draw_text, picture, scaled, ppm | K owns spans, blending, sampling and serialization |
| keys::Keys::{Keyboard,Keypad}, Key::{Arrow,Ok,Back,Named}, name | keypad, name | app lends immutable table and named bytes |
| keys::Held {shift,control,alt,meta}, bit, of, types, chord_matches | bit, held, types, chord | K maps side bits to modifier flags and matches UTF-8 chords |
| keymap::key | key | K owns both columns and code names |
| remote::Direction::{Up,Down,Left,Right}, nearest | nearest | K selects in input order from borrowed stops |
| paint::GROUND, INK, DISABLED_GROUND, DISABLED_INK, SCRIM | paint constants | immutable colours |
| paint::Control {node,rect,clip}, Scroller {node,port,content,offset}, Painted {frame,controls,scrollers,visited} | paint outputs | stage owns until present, input reads last presentation |
| paint::View {snapshot,companion,scroll,focus,caret,typed,pictures,size}, paint, label | paint_actions, walk, face, label_next, label_push, label_part | borrow scene for one walk, preserve child and dialog order |
| host::Calls::call, Http::fetch including () defaults, Keyboard, Leave, Pictures, Search | host requests and completions | app owns callbacks, session owns outstanding identities |
| host::After::{Stay,Leave,Close}, Host::boot, boot_product | boot, after | one session per engine, engine owns plan and capabilities |
| Host::snapshot, companion, focus, retained_counts, presented, stale, find, text, url, size | host queries | session retains scene, focus, edits, scroll and frame, engine owns URL |
| Host::set_focus, search_with, resize, settle, wake_with, unanswered | turn, finish_pass, sources, keep_picture | session drains calls, mail, work and commands before taking a revision |
| Host::stage, stage_with, present, frame | presentation transitions | replace frame before acknowledging one unshown revision |
| Host::key, repeat, press, field_text, enter | strike, field, event requests | session owns ring, edits and pending events |
| Host::pictures_with, keyboard_with, leave_with | host registration | app owns providers, session retains pictures and outstanding field |
| Host::lend_clock, deadline, wake | timer requests | engine owns deadline, host supplies time |
| Host::keys_are, keys_held, key_down, key_up, stroke | typing transitions | session holds physical modifier bits, K decides command and edit |
| host::TOUCH_SLOP, Host::pointer_down, pointer_up, pointer_leave, wheel, touch_down, touch_move, touch_up, touch_cancel, slop_with | pointer transitions | one held button and first contact, release or cancel consumes it |
| wayland::run | platform boundary | Wayland owns seat, protocol, buffers, file descriptors and poll loop |
| GTK trial desktop::run, main, session::drive, Input::{Press,Edit,Resize,Close}, Face {id,rect,kind,enabled,name,text,placeholder,secure}, Page {pixels,size,faces,edited,shown} | platform trial | GTK owns widgets, channels and display acknowledgements |

The current evidence was made on compiler 3214567e and rustc 1.100.1;
AUDIT-RESPONSE.md lists every stage and its counts.

Use the pinned environment with the Exact3 reference checkout.
Run `./check.sh` for checks and `./check.sh bench` for raw pairs.
The first workload is Held::bit on mixed key codes, alternating order,
comparing checksums and recording elapsed nanoseconds. No adoption decision
follows from shared machine timings.

## What runs today

The integration is a partial port. Read the interface table as a map of
the API, including boundaries that remain in Rust. See [coverage.csv](coverage.csv)
for the scope of each claim. Nine implementation files are complete.
The production rows still partial are host.rs and paint.rs. For a partial row, the rung applies to the work
named in that row. The complete session and platform have no such claim.

* K owns the two keymap columns, held-side masks, chord matching, key
  names, keypad lookup, nearest-stop search and ties. Rust projects the
  public enums and collects the iterator. Immutable caches supply Rust's
  static string and glyph borrows. Decisions still run on each call.
* K owns the glyph table, line breaker, metrics arithmetic, rasterizer,
  clipping, blend, resampling, PPM bytes, child order, masking and paint
  choices. K joins the runs and picks the first style. Rust lends buffers,
  projects clips and returns the public vectors. Rust still walks the scene, calls the
  application and holds the native controls, scrollers and painted frame.
* The exclusive session loan is 13 u64 words initialized by lx_boot.
  The Rust host only passes the loan. K owns size, focus, ring, dirty
  and posted bits, revision and receipt, outstanding keyboard identity,
  call counter, close, preventDefault and physical modifier state.
  A pending revision blocks replacement. A missing receipt leaves it
  pending. A successful present takes one revision and clears stale.
  K requests each engine and mailbox operation and orders source refreshes.
  K also keeps the table of outstanding calls (lx_call_put, lx_call_take,
  lx_call_count): which identities are unanswered and the slot of each.
  Rust keeps the capability in the slot K names, retains the live engine
  and applied scene, dispatches effects and acknowledges the revision.
* A separate ten-word loan stores the pressed target, contact and slop.
  Pointer requests choose aim, activation, scroll, settle or no action.
  The adapter lends the presented controls, requests engine flags and
  delivers the chosen action. Typing requests use a borrowed keypad and
  scene reading order. The engine still owns event delivery and handlers.
* One byte per Answer or Typed records consumption. K chooses delivery
  or cancellation on give and drop. It streams the plan wire bytes from
  borrowed nodes and drives a FIFO, including the unlock before wake.
  Rust holds Arc, mutex guards, opaque payloads and the wake closure.
  The joined build uses base 007 and the unchanged PlanValue, plan_value_tag
  and plan_values_wire_tag declarations from the pinned plan snapshot.
* The BDF build reads through a host request. K parses, indexes and
  formats the glyph table. Cargo invokes the statically linked build
  driver. It supplies file operations, workspace and native diagnostics.
  The standalone K build uses committed glyphs. Both tables are checked
  against the stock build. The reexports, Wayland and GTK trial stay Rust.

## Reproducing the evidence

Use the environment in [PORTING.md](../../PORTING.md) with the
compiler pin, Exact3 pin, pinned Rust toolchain, offline Cargo registry,
Python 3, Clang and Node. The default Rust source is EXACT3_BASE. To
use another checkout set RUST_TREE. The default target is a newly
created temporary directory if CARGO_TARGET_DIR is absent.

| Invocation | Work |
|---|---|
| `./check.sh` | Compare stock and adapted tests, K replays, negative cases, generated inputs and binding failures |
| `./check.sh bench` | Also run ten pairs of modifier lookup measurements |
| `./check.sh standalone` | Build the optimized K library and bindings with Lean, without a Rust checkout |
| `./check.sh replay` | Run the committed vectors and private tests without a Rust checkout |
| `./check.sh probe` | Sample the corpus for development |

Before compiling, the driver checks all 17 vendored base sources against
the snapshot 007 hashes in vendor/SHA256SUMS. In a full checkout it
also compares the bytes with the published snapshot under base/snapshot.
It prints the matching snapshot for each file.

The driver refreshes a disposable Rust workspace in
`$CARGO_TARGET_DIR/linux-check/tree`. It prints the location of the new
`linux-check/evidence.json` and puts benchmark samples in
`linux-check/oracle/bench.txt`. The copies checked into this directory
are publication snapshots. A run leaves them and all other sources
unchanged. The math harness compares NaNs by class and all other
results by bits, including signed zero. Wire encoding preserves the
original number bits, including NaN payloads.

The source order lives in oracle/check.py. It joins the records before
their consumers, removes the redundant fields import in base number and
expands indentation. Compiler-generated bindings and the Rust test tree
stay under the supplied target. oracle/install.py applies the partial
module replacements and copies full replacements from oracle/adapter.
The test build can force one generated binding at a time to fail before
entering K. The driver requires both a passing normal run and a failing
witness for each binding used by the adapter. It also requires that
each answer K returns is used: `LX_ALTER=name` makes a binding return a
changed value, and `LX_ALTER=name:out` flips a bit in every element of
each output slice after K wrote it. For every binding the tests visit,
the harvest must then print a different row or an unmodified stock test
must fail or hang. `LX_TRACE=name` marks each call of a binding in the
harvest output, and for the twelve bindings whose answers are public
rows every row of that kind that calls the binding must change. An
adapter that calls K and returns the Rust answer, always or only for
some inputs, fails this stage (AUDIT-RESPONSE.md, Finding F and
Question 1; oracle/faults/).

Generated inputs are compared with the stock debug crate, panics as
refusals: oracle/generated.rs (chords, widths, wrapping, measurement,
all Unicode scalars), oracle/geometry.rs (fill, border, invert, text,
picture, inner, rectangle arithmetic, snap and nearest, with negative
sizes and the i32 limits), and oracle/fonts.rs (whole BDF fonts through
the verbatim stock build.rs body, refusal text compared exactly, and
the same fonts again under smaller output limits). Each runs a million
inputs per entry point. K writes at most 4,294,967,295 bytes of glyph
table; a larger table is refused with a message saying so.

The mutation command, run once per implementation file from a scratch
TMPDIR, is

```
kmutate FILE.lsrk --root . --max 40 --jobs 2 \
  --run 'CARGO_TARGET_DIR="$KMUTATE_ROOT/.t" ./check.sh replay >/dev/null 2>&1'
```

It replays every committed vector and private test on the three laser
test arms. Results are in oracle/mutations/FILE.tsv and the reasoned
survivors in mutation-survivors.tsv. A survivor that needed a vector is
also seeded in oracle/mutations.py, so the ordinary check proves it is
refused. The intentionally rejected inputs under repro/ are separate
from the library and tests.

Scaffolding is excluded from the port count. The eight handwritten
adapter modules (oracle/adapter) contain 783 lines. The installer
(oracle/install.py) has 372 and the Cargo file driver (oracle/forge.rs)
55. The rest of the harness contains 4,510 lines. That is check.sh and
the other Python, Rust, K and JavaScript files under oracle/: the
harvest, the generated-input drivers, the mutation probes and the K
checks. These are wc -l counts that leave out vectors, results, raw
timings, fault diffs, vendored sources, reproducers and generated
bindings.
