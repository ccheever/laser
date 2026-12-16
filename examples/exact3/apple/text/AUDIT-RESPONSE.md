# Apple text audit response

The audit at 9103dc16d5 confirmed the five rung 2 rows. No row has been
promoted. The three partial rows name the remaining Rust work in
[coverage.csv](coverage.csv). The two replayed rows are unchanged.

## F1 · Clean checkout and scalar mutation inputs

The group driver changed after the old scalar sweep. The fallback then
tried to read a nonexistent lib/measure.lsrk. It now reads the group-root
measure.lsrk and reconstructs the actual K replay with the lead's vector
generator. The full stamp includes group.py. Reuse after another driver
change also requires an identical replay, vectors, K source, runtime,
vendor files, types, runner and compiler pin. A replay mismatch reports
the affected file before any Cargo compilation. The final audit checks
the same stamps again.

The new measure sweep sampled 40 changes. A product-route mutation
survived initially. The Rust generator now includes all eight combinations
of product, selection and canvas for empty, null and present plans. The
new sweep rejects 37 changes and records the other three as equivalent
in [mutation-survivors.tsv](mutation-survivors.tsv). The old 12 samples
were discarded. The complete run writes binding controls, Cargo traces,
glyph faults and the archive link to [evidence.json](evidence.json).
The separate build mode was checked with no Rust source tree available.

## F2 · Paragraph edge and cache history

The stock trace in oracle/cache.rs changes only text_box_edge between
Auto and Cap. The committed cache.txt now holds 231 observations. With
the same label and width, the native paired history gives 1, 2, 2, 1
for Auto, Cap, Cap, Auto. This proves both initial platform calls and
both subsequent hits. Mutation m15, which stops before the last word,
fails test_apple_cache_0. The variable-length key test independently
changes the sign of zero and NaN bits in each numeric and integer slot.

The Mac adapter now asks K to decide admission even for zero runs.
A separate run inserts A1's unconditional platform return into the
adapter. The history detects the missing cache and exits 17.

## F3 · Consuming the published width

The generated binding probes could detect a discarded result in their
own caller. They did not cover A2 inside PlatformStyledMeasure. The
additional oracle/width.rs example uses the actual adapter with a
scratch binding that flips the low bit of loan[0] after publish returns.
The callback records every word and returns the received width. The
test compares with stock for a finite width, negative zero, min-content
and max-content. The unmodified adapter carries all four changes. The
seeded adapter uses the original Rust width match after calling K and
loses all four. The test requires exit 17 and checks the loss count.
See adapter_width and generated_cache in evidence.json.

## F4 · Feature refusal

The new replay accepts 16 features and refuses 17, with the exact row
length in both cases. It also accepts eight axes and refuses nine.
The schema CSS writer has its own limit, and the outer append rolls back
on failure. Those two properties hid m08 even in a public refusal test.
The inner row test checks that the invalid input did not begin appending
before it failed. The reviewer mutation now fails
test_apple_style_pair_limits. Additional vectors cover short text and
CSS storage and a missing or out-of-range paragraph.

## N1 · Cursor payload

Before the fix, test_apple_cursor_nan_payload failed on native O3,
ASan/UBSan and Pilot for cursor 0x7f800001, block 64, height 2147483647
and 783323677 lines. K now quiets the original bits to 0x7fc00001,
preserves the previous cursor and handles negative payloads. The wire
replay and the generated record driver test this behavior. A separate
pair of vectors catches a dropped lower viewport clamp.

## Remaining limits

The binding still caps a single owner slice at i32::MAX elements.
The adapter asserts on an exhausted append. Short-arena tests cover
rollback. The check does not allocate four GiB or establish equivalence
at that size. The session, platform and dependent limitations, matched
Swift failures and run counts are in [REPORT.md](REPORT.md).

## Additional checks

A focused check simulated separate byte changes to group.py, vectors.txt,
measure.lsrk and vendored fields.lsrk. The first changed only the driver
bytes and kept the generated replay identical. The other three invalidated
the record. The group runner now checks the effective scalar hash even on
a full stamp match.

The expanded sweeps also found uncovered guards on CSS storage, run
append failure, paragraph offsets, numeric axis slots and the lower
viewport clamp. The new tests cover each one. A seeded rollback loop
using >= instead of > kept popping an empty arena. I stopped the first
stalled replay and discarded that result. The repeat used a 30-second
limit for the Wasm invocation. The unmodified source passed that stage
before seeding.

## Final verification

On the integrated tree at 31a620780c, the full check exited zero from
a fresh export with no evidence file and no LANE_ROOT. All four test
arms passed 533 cases each. The final audit recorded 34 skipped calls,
34 substitutions, the live caller counts, both detected glyph faults
and a successful six-archive link. Of 232 sampled mutations, 224 were
rejected and eight were equivalent. A repeat of `./check.sh mutate`
validated and retained all ten records. The group digest and counts
matched after copying evidence.json back to the working checkout.
