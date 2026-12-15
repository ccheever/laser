# GPU device port study

[observed] All 94 Rust tests pass with Bun 1.4.5 on PATH. First run
with system Bun failed after 49 library passes with
“Bun 1.3.14 is older than the pinned Bun 1.4.5” and “stale command
reader; fix: run the frames generator”. No fixtures changed.

[observed] The first slice compares 16 formats and 16,080 extents,
including UINT32_MAX. Dividing first avoids overflow in ceiling division.
No heap is involved. One three-arm test and Wasm passed. Lean approved
21 of 26 sites in this slice. Replacing the eight-pixel block with seven
failed all arms. The generated Rust interface returns a Result per call.

Plan for baseline after correctness checks: alternate release builds of
the Rust and K implementations on identical repeated recorded-frame
decodes, including output inspection. Record raw elapsed times, median
paired change, same-program noise and peak process RSS. This tests a
codec boundary only. It cannot establish integrated replacement parity.

[observed] Lifecycle uses five independent bits and compares positive finite
scales as unsigned IEEE payloads. Of 30,000 seeded events across three starting
generations, all action fields, errors and post-states matched Rust. Recovery
at the maximum generation is included. This and serial wake handling use no
heap. The shared Signal cannot be implemented by a lexical edit loan. See
lane BLOCKERS.md. Serial tests do not establish scheduling behavior.

[observed] The two schema files and frame corpus (16,724, 1,282 and
151,847 bytes) match both the Rust generator and the ring files. The
schema is K constant data, transcribed from the macro declarations with
a one-time local script. An explicit stack drives decode, encode and
example enumeration. A 1,024-token JSON stack trapped with BoundsTrap
on the command list. 2,048 passes the full pinned schema. Lean initially
reported "Lean cutpoint check failed" on gd_choice and gd_tree. A named
bound and explicit stack invariant with capacity check fixed that.
The first harness expected 83 native reply examples, got status 0
instead of 12 at ordinal 83, then counted the extra three surface values
and verified all 86. Bytes currently occupy one word each internally.
This simplifies shared traversal at a large memory cost.

[observed] Revised evidence ladder after merge ede7efbc. Input probes in a
disposable build record calls and committed base frames. A separate binary
links the stock debug library, deduplicates inputs, checks the whole and
cached answers and records expected bytes. The disposable build adds a
field to one manually constructed private test view. It is not integrated
evidence. The initial set contains 63,595 distinct vectors. The first
300 passed all three arms. Pilot uses a fresh fuel allowance per entry.

[observed] Validation stages hash entries separately from committed
entries. The maps own numeric indices into the same allocation as the
frame. This avoids cloning the base on validation and charges zero entries
for an empty frame. The first native replay of all 63,595 distinct vectors
matched including counts, command indices and complete reasons. The
43,106 non-validation vectors passed the three arms. Repeated generated
scenes can share one committed prefix in a Pilot entry because each
candidate is cancelled or refused before the next. Full independent
prefixes are used in native replay.
