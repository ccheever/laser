# Bake audit response

## Independent review at 31a620780c

The reviewer found no different answer on the original code. The four
complete sources and three partial sources stay at rung 2.

* **F1, a12.** The Rust probe lends the original lint body a scroll
  with edges 100, NaN and 40, then replaces NaN with 120. It checks
  both the warning and silence. Only the layout service is replayed.
  The named fault `nan_edge` loses the finite maximum and fails replay.
* **F2.** A parent link per row forms the preorder stack. Each row
  enters and leaves it at most once. The forward pass inherits hidden
  and placeholder state and folds direct child edges. The reverse pass
  propagates image and canvas descendants. Diagnostics still follow
  preorder. Time is linear in rows and their data, with one K arena.
  The new `lint_scale` command compiles 1,000 through 32,000 hidden
  buttons, verifies both answers and records medians of five calls.
  On the same machine before the edit, K took 331 and 1,118 ms at
  16,000 and 32,000 buttons. The first corrected run took 3.14 and
  9.99 ms. Rust includes layout, K starts with the packed frame loan.
* **Missing node.** The adapter skips absent IDs and writes the actual
  emitted count. The probe inserts three absent IDs before, between
  and after valid nodes and checks the entire loan against the clean one.
* **a4 and a7.** Signed-zero viewport pairs and MIDI grants containing
  `x\rdevice.midi` versus `x\ndevice.midi` now run in fixed replay.
  `negative_zero` and `bare_cr` both failed the focused Wasm replay.
  The other eight non-equivalent reviewer mutations were already refused.
* **a11.** [The equivalence ledger](mutation-survivors.tsv) records
  the undecodable join. Neither range can end before a visited PC.
* **Vendor drift.** Refreshed decode and viewport from the plan owners.
  Joined output compared equal before and after the three unused
  declarations changed. The base text module matches snapshot 007.
* **Sweep.** The two files with changed replay cases had 80 faults.
  The focused stage refused 68 and the full Wasm check refused nine
  more. Invalid property keys and invalid UTF-8 in the layout error
  now refuse the remaining three. See [seeds](oracle/review-seeds.tsv)
  and [rechecks](oracle/review-recheck.tsv).
* **Adapter and integration controls.** Each entry is checked against
  the raw return, including a control substituting the recorded Rust
  answer after a changed K byte. Growing byte outputs saturate at
  u32::MAX. The integration comparison checks the failure multiset,
  suite counts and exits, retaining both raw failures in evidence.

### Rechecks and continued work

The three-arm fault runs passed 59/61 lint cases with the NaN fault,
60/61 with negative zero broken, and 151/152 host fact cases with CR
treated as a line break. The unchanged implementations passed all
cases. All 47 named faults and 99 adapter controls were refused.

After closing the lint and facts findings I adopted the newly
published computed style provider for layout. Its direct parent fault
failed 74 of 128 tests. Of 40 seeded mutations, the focused stage
refused 32 and the full Wasm audit refused six. An added single-row
guard refused one more. The last mutation trapped in the [native
boundary test](oracle/limits.json) on the largest aligned ancestor
loan. [The file ledger](coverage.csv) keeps layout partial and names
the remaining solver and style work. The three test paths still need
the driver to obtain real product data from the producer requests.

## Earlier review

This response records the campaign on 91ed8193. See [the current
report](REPORT.md) for the subsequent compiler run and [the per-file
table](oracle/mutation-files.tsv) for changes to the mutation results.

The independent audit confirmed four complete source files at rung 2.
Three partial sources still depend on Rust for live evaluation, style
publication and the layout job. Three Rust test files have incomplete
end-to-end K replay. [Coverage](coverage.csv) records the ten rows.

## F1. Backward and self conditional branches

I added the two-resource Rust cases before editing K. The old code
returned `00 00` where Rust returned `00 01` on the reported action.
The old three-arm run passed 1,207 of 1,213. Six tests failed across
JumpIfFalse and JumpIfNone at targets 0, 9 and 10. Wasm also reproduced
the mismatch. These cases deliberately bypass Plan validation.

[clock.lsrk](clock.lsrk) now keeps the preceding instruction's offset.
For a target at or before the conditional, the scan starts with that
predecessor. A forward scan advances the predecessor at each decoded
instruction. Only a decoded instruction can start the else arm.
[branch_cases](oracle/harvest.rs) tests both opcodes with eight targets
each. The `clock_back` fault restores the old predecessor. The m4 change
from strict to inclusive comparison returns the same target at equality,
as explained in [the survivor table](mutation-survivors.tsv).

## F2. BindLocal under a dated branch

The same probe supplies the reported LoadDerive, JumpIfFalse, Pop,
BindLocal, LoadLocal, StoreSlot sequence and the JumpIfNone variant.
At target 11 BindLocal lies outside the interval and the result is
`00 00`. At target 12 it is inside and the result is `00 01` despite
Pop clearing the current statement. The `clock_local` fault removes
the branch condition exactly as m3 did. The generated run also varies
action bodies, nested branches, targets, local loads, truncated code
and arbitrary opcodes.

## F3. Fractional viewport formatting

[lint_cases](oracle/harvest.rs) runs Rust's lint on a zero-size press
at (0.75, 0.6) and checks the full diagnostic, including `1×1`.
The other cases include the binary32 neighbors of 0.5, the last
value below 1, and half-integer ties. The `fraction` fault moves the
exponent cutoff from 126 to 127 as in m7. Generated viewports now
include arbitrary bits and values throughout the interval [0.5, 1).

## F4. Other unguarded boundaries

* **Scroll extent (m1)**. The [frame probe](oracle/probe_walk.rs)
  supplies a child ending at 10 pt. Each of 9.5 and 10.5 pt is tested
  at equality and at the adjacent binary32 heights on both sides.
  The original Rust lint receives these frames through a recording
  layout callback. The `half_point` fault includes both endpoints.
  Kernel operations also construct List nodes with absent, false
  and true virtualization. This reaches the m8 arm even though the
  source compiler rejects an unbounded virtualized list. The
  `list_lint` fault removes List from dispatch.
* **Field overflow (m12)**. [The K guard](oracle/guards.lsrk) checks a
  zero-length field span at the end, a length or offset one past it,
  and offset 1 plus length 0xffffffff. The `field_wrap` fault changes
  validation to a wrapping addition. Wasm also tries the malformed
  loan through both public shape validators.
* **Accessibility text size**. Both Boolean and numeric fields now
  have Rust vectors at 20.999998, 21, 21.000002, negative zero, both
  infinities, maximum finite binary32 and NaN. The named faults
  `viewport` and `font_scale` change the threshold and divisor.
  Generated fonts cover arbitrary bits. At round 142 a signaling NaN
  converted to different NaN payloads. The comparator checks the full
  one-field numeric record header before comparing NaNs by class.
  Other payloads and signed zeros remain byte-exact.

## Additional work

The generator varies shape field names, types, elements, field ranges,
resource names and sources, and composes grant strings from tokens and
whitespace including near misses. The sparse-ID concern is covered by
a Rust tree with IDs 17, 42 and 0xfffffffe and a missing root. The K
walk searches sorted wire IDs and uses space proportional to the loan.
The first adapter edit accidentally added a word to layout requests.
Eight failing request vectors caught it. The two-word request rows
were restored before the expanded replay.

The tree port now resolves component fills and caller frame prefixes.
The layout port now selects leaf sizing and default canvas dimensions.
The Rust probes extract the original selection blocks into the oracle
only. K implementations and vendored declarations are checked in.
The K build needs no generated Rust data. The check scripts take
their paths from the environment, and verify that vendor/base/text.lsrk
equals the newest base snapshot, 006. The stale list has no bake entry.

## Verification on 91ed8193

The full run harvested 1,455 Rust answers at fa6a2bcc. All 1,529
cases (including 74 K guards) agreed on optimized native, sanitized
native and Pilot. Wasm replayed all 1,455. Both optimized builds
reported 878 approved sites and 668 residual sites. All 21 bypasses
of the K entry points failed the replay and all 31 [named K changes](oracle/mutations.tsv)
failed their selected tests. The native generator compared 25,000,000
results in 1,000,000 rounds. These are calls, including repeated inputs.

### Mutation audit

I ran kmutate with seed 2 and 40 changes per implementation file.
[The original logs](oracle/response-seeds.tsv) cover all 18 files.
The first nine used the 1,116-vector corpus from e095dd738. They were
midi, activities, layout, tree, settle, frames, dimension, scope and
resource. The other nine used the 1,455-vector corpus from d105bf59d.
The target files were byte-identical to their final versions.
All copies joined the local K, built with Lean for wasm32 and ran
the committed Rust vectors and the available guard tests.

Of 720 changes, 689 failed immediately. [Rechecking all 31 survivors](oracle/response-recheck.tsv)
with the final vectors and tests rejected 22 more on Wasm. They cover
exact-fit tables and strings, the u32 output limit, clock instruction
decoding, the source name, missing surface fields at depths 32 and 33,
unused tables, cross-source fact names, empty records, invalid UTF-8
and page loans, lint ancestry and properties, integer formatting,
multi-round scheduling, nested count overflow and empty arm selection.

The remaining nine include eight equivalent changes explained in
[mutation-survivors.tsv](mutation-survivors.tsv), which also retains
the equivalences from prior runs. The ninth drops the output-size
guard at resource.lsrk line 34. A near-4-GiB input cannot fit with
the Wasm descriptors. The [native test](oracle/limits.c) maps zero
pages and calls the real writer. For 4,294,967,290 bytes both builds
report short output. At one more byte K returns -3 and the changed
writer traps with status 2. Thus 712 changes are refused and eight
preserve the result. [Native results](oracle/limits.json) include the
compiler pin. Rerun with `./check.sh limits`, or use `./check.sh audit`
for both the Wasm and native campaigns.

### Integration limit

The full check exited 1. Stock and adapted contract runs both passed
2,275, failed the same 116 tests and ignored four. The dependent
exact-agent-mcp passed all 19 tests twice. The six runner failures in
scope have matching normalized output. No row advances to rung 3.
The full run used d105bf59d. Expanded Wasm guards and native size
tests passed separately against the same implementation. See the
[report](REPORT.md), [recorded results](evidence.json) and
[remaining dependencies](BLOCKERS.md).
