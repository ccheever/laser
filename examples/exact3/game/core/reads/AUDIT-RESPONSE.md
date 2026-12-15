# Reads audit response

Both reviews confirmed the five test rows. I changed the read.rs row
to partial before editing the implementation. The [report](REPORT.md)
and [receipt](evidence.json) give the results of the new run.

## F1 and findings 1a through 1c

I added the inputs to [the Rust probe](oracle/boundary.rs) and ran it in
the original and pre-fix adapted trees. Of 21 added observations, 17
differed. Three were differences in overflow diagnostics. The other
14 were panics where Rust returned. The first K test for the wide row
also failed on all three engines (40/41). The original Rust answers
are committed in [boundary.txt](oracle/boundary.txt).

| Input | Change | Regression check |
|---|---|---|
| has at 2^32 and usize::MAX | K computes a full-width word offset and a slot within a single loan. It checks bounds before narrowing a slice index. | The probe marks 0, 63, 64, 127 and 4095. test_gc_read_wide_mask also distinguishes an absent word at 2^38 from a wrapped inline word. |
| contract on both vectors | K compares full-width capacities and bounds. It reports checked overflow relative to the caller's usize maximum. The adapter raises the same panic and applies the two decisions in order. | The shared probe compares lengths, capacities and panic text at 2^32, 2^40 and the 64-bit multiplication limit. test_gc_read_wide_contract covers both target widths. |
| row with a wide slot | Op 17 accepts a full column while keeping the entity fields u32. K routes the unmodified slot through fault suppression, owner comparison and outside recording. | The probe includes an unrelated entity, a stale generation, an inactive recorder and MissRow. test_gc_read_widths checks the adjacent invalid entity fields. The wide mask test checks owner growth and an unchanged short loan on Full. |

The tests check the length and selected word for large owner masks
without allocating a multi-gigabyte vector. The native adapter lends
only the selected word and uses the existing Vec for storage.

## F2 and finding 3

The old release Wasm check failed twice with E0531 and once with E0425
on Look. Encoding and decoding now use the enum's target condition.
The formatter takes a layout from K and no longer matches Look.
For a missing required row, release Wasm calls the provider's E1202
column_missing with the component index. The native path uses the
phrase selected by K with the provider's entity and type displays.

The full check runs the following in both scratch trees.

```sh
cargo check --offline --locked --release --target wasm32-unknown-unknown -p exact-game-core
```

This checks compilation. Node runs the K Wasm replay. The linked
Rust suites and the refusal text comparison run natively.

## F3 and findings 2a through 2d

[The mutation runner](oracle/mutate.py) seeds each change from the
reviews. It requires a named failing test for every compiled variant.

| Seed | Distinguishing observation in the native and Wasm replay |
|---|---|
| dt_f64_div | At 16,777,217 and 33,554,435 Hz, round the rate to f32 before dividing. Rust gives 0x33800000 and 0x32fffffe. |
| transform_offset | The Transform starts with word 0 followed by word 37. The replay checks both. |
| empty_false | Check emptiness before the first spawn and after it. |
| len_constant | Check counts 0, 1 and 2 as the world grows. |

The paired native harness also compares raw duration bits with Rust
at 22 named rates and a million generated rates. It includes zero and
u32 maximum.

## Finding 4 and the compiler notes

The dependency name test compares each byte of a parameter directly.
The remaining eq_at calls have literal needles. Same-length changes
from Row to Xyz and Life to Look are explicit seeds. The group has no
private base copies, Unicode tables, serde decoder or platform math
functions. It joins World and Tree from the shared checkout.

## Runtime ownership

Every original read.rs function body is removed in scratch. The
adapter still supplies the Rust object layout, Arc and OnceCell,
backing Vec storage, typed guard lifetimes and unwind state. It lends
stack windows and dispatches K's selected effect to the requested bank.
K selects the diagnostic name, fields, missing-row classification and
wording. Rust forwards the fields to the caller's Formatter and raises
the target-specific error. The K-only recorder drives the replay.
The native probe rejects an early return from each exported binding
and requires evidence that the injected branch ran.

The separate [kmutate results](mutation-results.tsv) cover each file
in join. [Survivor notes](mutation-survivors.tsv) explain each
unchanged result. The first pass accepted removal of the high-word
bounds check. The new 2^38 case exercises the wraparound directly.
A separate change made the subtree helper emit Lives at every step
after the three column observations. test_gc_read_subtree_end checks
the last valid step and the first invalid step directly.
