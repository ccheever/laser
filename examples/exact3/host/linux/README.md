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
