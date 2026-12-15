# WebView independent audit response

The reviewer reported agreement on all 4,252 comparisons. Those inputs
were run by the reviewer. The counts in evidence.json come from this
lane's separate checks. The three implementation rows remain at rung 3
for the behavior the reviewer verified. The other two rows describe
replayed Rust tests. Each original Rust file appears once in coverage.csv.

## W1. Rust serde ownership

The adapter still supplies seven Serialize and Deserialize derives. The
source rows and the README now identify each one. The K coverage claim
excludes these serde representations.

| Rust file | Rust-owned forms |
|---|---|
| artifact_jail.rs | SheetDetent |
| lib.rs | PartitionKey, PartitionKind, WebViewHandle, DelegatedPermission, IsolatedMessage |
| native.rs | NavigationPolicy |

I checked the three rows against the seven derives in oracle/adapter.
The adapter has 1,361 lines. Its public types, serde implementations,
typed projections and host calls remain Rust. A round trip using the
same derive on both sides would give no evidence of a K serializer.

## W2. Eight-byte write guard

The private K test test_wv_word_capacity writes at offset one. A slice
of length eight leaves seven bytes, so the write must return false
without modifying any byte. Length nine leaves exactly eight bytes.
The test checks the complete little-endian word and both neighboring
bytes. It also checks an offset past the end. In an isolated three-arm
run the original passed and both the reviewer's <7 edit and the <9
edit failed. Both edits are permanent seeds in oracle/mutations.

## W3. CSS entry point

wv_css is private. The K function wv_style calls it before updating
the declaration map. The generated binding trace now requires a call
to every exported WebView function. No CSS exception remains. The
joined K tests still exercise CSS inputs directly, and the style tests
cover formatting, insertion, replacement and refusal through the public
path. The Rust suites link the original uninstrumented bindings.

## W4. Platform code

The README explicitly limits both tables to the assigned Rust files.
The real Swift, Kotlin and JavaScript hosts remain outside the port.
Source checks and byte searches cover their files as inputs. This
Linux run cannot establish device behavior or Swift compilation.

## W5. Skipped clamp edit and the equivalent comparison

The audit's line number referred to the multiplication above the
clamp. The named mutations now select the comparison by text and
by the function called in the test. Vector 516 reaches the initial
sheet clamp with a negative viewport. Vector 529 requests the next
f32 above the resize cap. Reversing either comparison must fail.
Vectors 513 through 529 cover adjacent values around the viewport
minimum, resize floor and computed cap, signed zeros, infinities,
a subnormal, the largest finite value and NaN. NaNs match by class.
Other results must match the Rust bits.

Changing the minimum viewport comparison from >= to > is equivalent.
At equality the extra assignment writes 100.0 over 100.0. For NaN both
comparisons are false. The audit row of mutation-survivors.tsv records
this separately from the seeded kmutate sample.

## Verification

I ran the following checks from the crate subtree archived at 17825d672
on Linux x86-64. The compiler and toolchain identifiers in evidence.json
come from the active pin and rustc. All archived files retained their
original checksums.

| Command | Observed result |
|---|---|
| `./check.sh` | 530 Rust comparisons and 15 private K tests per build on native O3, ASan/UBSan, Pilot and Wasm. All 103 named edits failed. Lean approved 632 sites and retained 323 per target. |
| Integration phase of `./check.sh` | 530 answers matched through 33 direct bindings. WebView passed 12 tests. Registry passed 41 and ignored 23. |
| `env -u RUST_TREE ./check.sh k` | Same K results from committed sources and vectors alone. |
| `./check.sh bench` | Seven optimized pairs, recorded in oracle/baseline.json. |

The separate `./check.sh survey` examined all ten local K files.
It refused 354 of 360 edits with zero timeouts. The record-only file
offered no edits. Each of the six equivalent outcomes has an individual
reason in mutation-survivors.tsv. The independent reviewer's equivalent
viewport comparison is separate from those six.

The compiler changed during the survey. I reran artifact_jail.lsrk,
native.lsrk and navigation.lsrk with the new compiler. The combined
per-file counts and exact survivor set matched. The offline repository
gate also passed all 22 caps tests, issue format and 1,637 references.
