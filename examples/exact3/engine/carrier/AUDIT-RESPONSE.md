# Carrier audit response

The initial replay failed seven of 111 cases on optimized native,
ASan/UBSan and Pilot. A linked call to the previous manifest adapter
returned None for the empty name and rejected the 120-patch document
with “invalid Cargo manifest”. The new cases preceded the fixes.
[Coverage](coverage.csv) keeps all four production files partial and
the platform input file untouched.

| Finding | Change | Regression check |
| --- | --- | --- |
| C1, ignored JSON nesting | The newer unchanged style API parser follows parent links on the caller's tape. It skips deeply nested extension fields without a 128-level cutoff. | test_ec_asked and test_ec_answered cover 126, 127, 128 and 256 extra arrays. ignored_deep_fields_through_carrier also exercises 1,024. The generated call and answer comparisons cross the old cutoff. |
| C2, expanded patches | K reports a short output separately. The adapter doubles the checked loan and retries privately. The sorted TOML event reader supplies the key order for section and path emission. | The vector generator compares a SHA-256 over the entire expansion of 120 relative paths against the reference with a 201-byte root. test_ec_patch_retry checks short and exact destinations. The projections generator compares public patch text and errors. |
| C3, empty package | A distinct result carries a present empty string. Zero means the package name is absent. | test_ec_package_empty, cargo_refusal_and_metadata and a million Option comparisons including 125,000 empty strings. |
| A2, inline target | Treat kind 4 as a table for target dependencies. | test_ec_target_inline checks the path and terminator. cargo_refusal_and_metadata checks the projected path. The directed edit drops the equality case. |
| C4, drawing ownership | The ledger names Rust thread startup, channel, atomics and compare-exchange loop, catch_unwind, callbacks and recorder objects. | The original drawing tests and separate adapter tests run with exact_canvas_draw. This evidence covers the K decisions in those paths. |
| C5, linear scans | Build an immutable surface index with last-declaration wins. Use the base u64 map at up to half occupancy and keep dense reverse keys to repair swap-removal indices. Rehash after growth or a capacity's worth of deletions. | retained_handles_and_surface_index inserts and looks up 5,000 keys, removes 2,500, checks each moved handle, then reinserts. test_ec_rehash exercises tombstone cleanup and growth. Hash lookup is expected constant time. Collisions can still produce linear worst cases. |
| C6, skipped room and other entries | room has its own ec_room binding. Every observed native wrapper has an early-return trial in a binary that previously completed it. A failing exit and matching skip marker are both required. | room_tracks_stop_and_credit checks normal and stopped results. cargo_refusal_and_metadata covers ec_stderr on a failed completion. abi_error_through_drawing covers the ABI diagnostic. Evidence identifies completed calls and negative controls. |

## Reproduction

Run the [full check](check.sh) as documented in [README.md](README.md).
It compares base and TOML copies with snapshot 006. It tests directed
faults on native and Wasm, where the fault must build and fail an
actual replay test. The separate discovery command is

~~~sh
kmutate FILE.lsrk --root . --run 'python3 oracle/mutate.py --wasm'
~~~

Run it once per top-level implementation file. Each copy assembles its
own [ordered sources](order), [private tests](oracle/replay.lsrk) and
[committed vectors](oracle/vectors.lsrk). See the [sample logs](oracle/km/fixes),
[directed edits](oracle/mutations.txt), [equivalences](mutation-survivors.tsv)
and [evidence](evidence.json). The integration build uses the pinned Rust
tree. The independent K build needs only the checkout and the tools.
