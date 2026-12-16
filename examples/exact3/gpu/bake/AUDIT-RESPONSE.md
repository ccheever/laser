# Response to the gpu-bake audit

The baseline was the independent review of 9103dc16d5. The reviewed
implementation was unchanged when origin/port/exact3 was merged. The
regressions below were reproduced before changing the scanner. The
coverage table keeps the mixed shader pipeline below rung 3.

## F1 and F2 — results and refusals

The original Rust module generated the committed expected words.
With only the new vectors in place, the ordinary replay failed cases
286 and 288–292. The owner replay failed 5 and 37–41. The latter had
never been given a zero bound. These failures occurred on all three
laser test arms. The six reviewed inputs have these outcomes now.

| Input | Result in optimized Rust and K |
|---|---|
| Four words ending in bound 9 | Unchanged, even on an exact four-word loan |
| Bound 0 | Bound 1, inserted id 0 |
| Bound u32::MAX | Bound 0, inserted id u32::MAX |
| Unsigned constant with id 0 | Components 0 and 0, bound 9, no insertion |
| Signed type id 0 | Inserts the unsigned one and rewrites both components |
| Unsigned type id 0 | Inserts a constant of type 0 and rewrites both components |

Both paths now use WordStream. Separate flags record initialization,
signed and unsigned type presence and unsigned constant presence.
Zero is a valid key. The insertion offset is still zero when absent
because all instructions start at word five or later.

The adapter truncates spare words before surfacing a malformed stream.
It defers publication on the maximum bound. K computes the wrapping
increment. An ordinary Rust addition at the publication boundary lets
the actual overflow-checks setting raise the same panic before the
header or length changes. oracle/profiles.py builds all four combinations
of overflow checks and debug assertions. It compares both the panic
class and the entire Vec after catch_unwind on both adapter paths.
Each build ran 34 comparisons. Ten panicked with overflow checks off,
twelve with them on. Debug assertions did not affect these counts.

## F3 — ID lookup cost

One K digital search tree per set replaces both linear scans. Each node
holds a distinct full key. A child is selected by one more bit of the
search key, giving at most 33 node visits even when all low bits agree.
Tests include both branches, all depths, repeated keys, absent keys,
a refused root allocation and a refused child allocation.

The growth command compares every output word on both paths against
the pinned Rust implementation, including a maximum-size instruction.
One paired run gave the following milliseconds. Wall time varies on
the shared host. The check makes equality mandatory and prints timings.

| Signed ones | Components | Input words | Rust | Ordinary K | Segmented K |
|---:|---:|---:|---:|---:|---:|
| 20,000 | 20,000 | 100,020 | 2.009 | 1.429 | 1.651 |
| 200,000 | 65,532 | 865,552 | 10.528 | 11.715 | 6.041 |

## F4 — declaration grammar and behavioral controls

The original million composite trials remain. oracle/coordinate.rs adds
one million seeded modules compared directly with both K paths. Inputs
vary instruction order, widths 16 and 32, signedness and literal values
0 through 2, ids 0 through 7, composite arities 0 through 4, other opcodes
0 through 59 and bounds 0, u32::MAX and 8 through 11. Connected prefixes
make zero and reused keys frequent. The stream driver varies relocation
windows from one through 63 words. The automatic large-stream route
still runs on 1,048,585 words.

- M7 removes the presence check before registering a vector. One vector
  uses type 0 before declaration and another after declaration.
- M8 makes the unsigned arm independent. One id declared both signed
  and unsigned must register the constant only in the signed set.
- M10 is equivalent. A matching vector declaration cannot precede an
  insertion at word 5. The first instruction cannot be such an insertion.
- S1 is obsolete. Both bound extremes are valid in the wrapping build.
  A wrong increment is now a directed fault.
- S3 is tested with four-, five- and six-word header loans to gb_end.
  The separate four-word stream is a valid no-op in gb_coordinate.

The stage in oracle/coordinate_stage.py requires failed word comparisons
from **both** families for each of six faults, including M7 and M8.
It uses no archive digest. The two per-file sweeps use the fixed vectors
first and the combined coordinate suite for survivors. No Rust rebuild
or generated million runs inside a sweep. The first sweep exposed a
missing exact four-word loan and child-allocation refusal test. The
retained results reject 36/40 and 39/40 respectively. The five equivalent
mutations are explained in mutation-survivors.tsv.

## Other observations

- The 21 unrelated TSVs and original compiler and content pins remain
  recorded. The additional fingerprint now covers the driver scripts,
  shared helpers, vendor bytes and replay inputs. Earlier observations
  carry pre_audit_sha256 to distinguish their historical digest from
  this added integrity check. The default check verifies the archive.
- The stale-base list was absent on this host. Direct comparison found
  the vendored text module identical to the newest snapshot 007. The
  sibling device and manifest modules also matched byte for byte.
- The Rust differential now varies byte positions in each of the six
  variable-needle comparisons. See sampler declarations in samplers.rs,
  source digests in owned/census.rs, the planner in variants.rs,
  source lookup in owned/reading.rs and key and name checks in
  owned/required.rs. These checks include misses with matching lengths.
- The harness uses Cargo JSON artifacts, keeps generated output under
  CARGO_TARGET_DIR and can build K with RUST_TREE unset. The platform
  checks use the host's available tools. A validator process double
  cannot establish actual SPIR-V validation. No floating-point result
  or floating-point parameter crosses this port's K ABI.

## Continued work on the largest partial file

After the coordinate fixes, K took over seven reflection diagnostics.
The message driver passes name and Naga error bytes in 4 KiB pieces.
K writes each piece and decides whether to request more input. The
test corpus includes 35 original format results, exact and one-byte
short output windows, split names and invalid protocol states.
The generated oracle also places a multibyte character across the
transport boundary. Rust still supplies Naga values and assembles
reflection records. The reflect.rs row remains partial.

The new file's sweep rejected 39/40. The remaining change is equivalent
because code 4 returns before the changed comparison. The old sweep
results remain in place. Their additional driver hashes reflect the
new message branch in the replay generator. No earlier vector format,
test or verdict changed in that extension.

As a separate check of the fingerprint change, an isolated copy passed
archive verification unchanged. Appending a comment to each of six
drivers in turn made verification fail, and restoring the original
bytes restored success. These checks covered coordinate_stage.py,
owned_cases.py, mutate.sh, sweeps.sh, owned-mutate.sh and join.py.
They are integrity checks and are excluded from behavioral fault totals.
