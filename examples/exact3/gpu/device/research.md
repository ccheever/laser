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
