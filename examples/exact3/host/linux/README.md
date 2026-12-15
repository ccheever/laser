# Linux host

Experimental Exact3 port. [Coverage](coverage.csv) tracks what has landed.
The table specifies the intended interface, including boundaries still in Rust.
Names in the K column have the prefix `lx_`. Grouped method names use
the corresponding operation in the named module. Options have an explicit
presence bit so even node 0 and the largest u32 remain available.

| Rust API in host/linux | K interface | State and publication |
|---|---|---|
| lib modules answer, font, frame, host, keymap, keys, paint, remote, wayland and their reexports | corresponding groups below | names only |
| build.rs main | bdf | build host reads the font, K decodes into immutable rows |
| answer::Answer::give, Drop | answer | one completion per call, mailbox holds encoded result until take |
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
| paint::View {snapshot,companion,scroll,focus,caret,typed,pictures,size}, paint, label | paint, label | borrow scene for one walk, preserve child and dialog order |
| host::Calls::call, Http::fetch including () defaults, Keyboard, Leave, Pictures, Search | host requests and completions | app owns callbacks, session owns outstanding identities |
| host::After::{Stay,Leave,Close}, Host::boot, boot_product | boot, after | one session per engine, engine owns plan and capabilities |
| Host::snapshot, companion, focus, retained_counts, presented, stale, find, text, url, size | host queries | session retains scene, focus, edits, scroll and frame, engine owns URL |
| Host::set_focus, search_with, resize, settle, wake_with, unanswered | host transitions | session drains calls, mail, work and commands before taking a revision |
| Host::stage, stage_with, present, frame | presentation transitions | replace frame before acknowledging one unshown revision |
| Host::key, repeat, press, field_text, enter | strike, field, event requests | session owns ring, edits and pending events |
| Host::pictures_with, keyboard_with, leave_with | host registration | app owns providers, session retains pictures and outstanding field |
| Host::lend_clock, deadline, wake | timer requests | engine owns deadline, host supplies time |
| Host::keys_are, keys_held, key_down, key_up, stroke | typing transitions | session holds physical modifier bits, K decides command and edit |
| host::TOUCH_SLOP, Host::pointer_down, pointer_up, pointer_leave, wheel, touch_down, touch_move, touch_up, touch_cancel, slop_with | pointer transitions | one held button and first contact, release or cancel consumes it |
| wayland::run | platform boundary | Wayland owns seat, protocol, buffers, file descriptors and poll loop |
| GTK trial desktop::run, main, session::drive, Input::{Press,Edit,Resize,Close}, Face {id,rect,kind,enabled,name,text,placeholder,secure}, Page {pixels,size,faces,edited,shown} | platform trial | GTK owns widgets, channels and display acknowledgements |

Use the pinned environment and set `RUST_TREE` to the Exact3 checkout.
Run `./check.sh` for checks and `./check.sh bench` for raw pairs.
The first workload is Held::bit on mixed key codes, alternating order,
comparing checksums and recording elapsed nanoseconds. No adoption decision
follows from shared machine timings.

## What runs today

The integration is a partial port. Read the interface table as a map of
the API, including boundaries that remain in Rust. See [coverage.csv](coverage.csv)
for the scope of each claim. The three complete files are keys.rs,
keymap.rs and remote.rs. For a partial row, the rung applies to the work
named in that row. The complete session and platform have no such claim.

* K owns the two keymap columns, held-side masks, chord matching, key
  names, keypad lookup, nearest-stop search and ties. Rust projects the
  public enums and collects the iterator. Immutable caches supply Rust's
  static string and glyph borrows. Decisions still run on each call.
* K owns the glyph table, line breaker, metrics arithmetic, rasterizer,
  clipping, blend, resampling, PPM bytes, child order, masking and paint
  choices. Rust gathers measured runs, lends buffers, projects clips and
  returns the public vectors. Rust still walks the scene, calls the
  application and holds the native controls, scrollers and painted frame.
* The exclusive session loan is 13 u64 words initialized by lx_boot.
  The Rust host only passes the loan. K owns size, focus, ring, dirty
  and posted bits, revision and receipt, outstanding keyboard identity,
  call counter, close, preventDefault and physical modifier state.
  A pending revision blocks replacement. A missing receipt leaves it
  pending. A successful present takes one revision and clears stale.
  Rust keeps the object being shown and performs engine acknowledgement.
* A separate ten-word loan stores the pressed target, contact and slop.
  Pointer requests choose aim, activation, scroll, settle or no action.
  The adapter lends the presented controls, requests engine flags and
  delivers the chosen action. Typing requests use a borrowed keypad and
  scene reading order. The engine still owns event delivery and handlers.
* One byte per Answer or Typed records consumption. K chooses delivery
  or cancellation on give and drop. Arc, the lock, typed messages,
  value encoding, cross-thread wake, capability map, timers and app
  callbacks stay in Rust. The scene and engine snapshots in vendor/
  document available dependencies. Only base 005 is linked in this build.
* The BDF decoder checks the committed 95-glyph strike. The adapter
  bypasses the original build script. File input, Cargo integration,
  arbitrary strikes and the original diagnostic strings remain outside K.
  The reexports in lib.rs, Wayland and the GTK trial stay Rust.

## Reproducing the evidence

The driver needs the environment in [PORTING.md](../../PORTING.md), the
two pin variables K_PIN and EXACT3_PIN, the pinned Rust toolchain with
its offline dependencies, Python 3, Clang and Node. The target directory
must be disposable. The driver resets only its own linux-check copy of
the host. It never patches the reference or the test files. The default
check refreshes the evidence without timing. Add the bench argument to
include timings. The replay argument runs only the saved comparisons
without the reference sources. The smaller probe argument is for sampling
mutations. It does not establish a rung.

The source order lives in oracle/check.py. It joins the records before
their consumers, removes the redundant fields import in base number and
expands indentation. Compiler-generated bindings and the Rust test tree
stay under the supplied target. oracle/install.py applies the partial
module replacements and copies full replacements from oracle/adapter.
The test build can force one generated binding at a time to fail before
entering K. The driver requires both a passing normal run and a failing
witness for each binding used by the adapter.

Scaffolding is excluded from the port count. The seven handwritten
adapter modules contain 603 lines and the installer adds 201. The rest
of the harness, including check.sh, the generated-input driver, mutation
builder and K checks, contains 1,384 lines. These counts use wc -l and
exclude vectors, raw timings, vendored sources and generated bindings.
