# Response to the js-value audit

The independent audit found no wrong answers in the original program.
It confirmed six complete source files and five replayed test files at
rung 3. Those statuses remain in [coverage.csv](coverage.csv). This
response covers the six gaps in that review. The new runs are the
implementation lane's own checks. See [evidence.json](evidence.json)
for the compiler, executable hash, Rust toolchain, host and results.

## 1. The eighth colliding row

I reproduced M5 by changing the retention test in `rows.lsrk` from
`bucket<8` to `bucket<7`. The old compact check exited 0. With the new
vectors it exited 1 with `record 4875 op 7 failed`.

In `oracle/harvest.rs`, seven, eight and nine distinct payloads share
their first 64 bytes. They collide under the ordinary prefix hash in
both implementations. Each case sends three identical replies. The
second must retain all eight hits at the cap. The third must reuse
those handles. A separate replacement sequence inserts a new row before
the eight old hits, testing the other side of the retention guard.
`jv_cached` checks the answer, retained count and hit count on repeats.
`oracle/mutate.py` rebuilds M5 and requires an ordinary false result
from `test_jv_cache_bucket`. A trap or build failure fails the check.

I reran `kmutate` on all 28 implementation and snapshot files with
`python3 -B oracle/fault.py` in each copy. It uses the private K tests
and 4,914 calls from the committed sample. It rejected 976 of 1,039
changes, including all 40 in rows.lsrk. The two declarations-only
files offered no sites. [The sweep counts](oracle/mutations.tsv) and
[63 individual explanations](mutation-survivors.tsv) distinguish the
sampled sweep from the 33 named regressions. The full check validates
the ledgers, regenerates the sample and runs the named regressions.

## 2. Slab reads, object lookups and retained rows

- **SlabView** keeps the K-built offset table with the immutable slab
  and layout. `jv_open_loan` can take a sizing pass and a fill pass for
  a non-ASCII UTF-16 pool. `jv_read_loan` rechecks the frame and selected
  cell without validating the entire string pool again. The adapter
  borrows returned strings directly from the original loan.
- **Object** uses `jv_seek` and `jv_member` to choose a pivot, compare
  one borrowed key and narrow the range. K selects the final slot and
  action. Inserting or removing a key can still move the tail of the
  sorted native vector.
- **Rows** builds chain heads and links per reply in K. `jv_chain`
  selects by prefix hash and shape. A candidate needs matching shape,
  hash and full raw bytes. Reverse chain traversal keeps the earliest
  eligible old handle. Retention still caps each bucket at eight.
  Expected search cost is linear over a reply with well-distributed
  hashes. Many hashes mapping to one chain can cost more.

`oracle/grammar.rs` compares actual results at 200, 800 and 3,200
entries, including two replies using the same cache. It counts calls
to bound key comparisons by the binary search depth and verifies no
additional opens during a scan. The 3,200 lookups made 34,317 key
comparisons. The elapsed times in the evidence are observations on the
shared host. Correctness and operation counts determine pass or fail.

## 3. A fallback could bypass K

`oracle/adapter/gate.py` instruments a scratch copy of the generated
bindings after successful FFI returns. `oracle/probe.rs` compares the
public outputs with unmodified Rust and requires each of 25 named K
entries to run. The check then skips each entry separately and requires
failure. A second build restores the original Rust declared functions
and retains the private loan helper for sibling modules. It returns
identical bytes but fails the call check for `jv_array_index`,
`jv_lookup`, `jv_graphql` and `jv_project_source`. The regular Cargo
integration uses the uninstrumented adapter. No serde derive performs
parsing or encoding there. The twelve subprocess comparisons also
check panic text and which error takes precedence.

## 4. Stale shared helpers and checkout portability

The three vendored helpers now match base snapshot 006 byte for byte.
`oracle/snapshot.py` checks the newest numbered snapshot even on
`./check.sh build`. Generated Unicode K is committed. The full check
regenerates it from the pinned Rust compiler and compares the bytes.
The standalone build runs with the Rust tree unset. The full check
uses Cargo artifact messages and disables release LTO for rustc links.
Linux x86-64 was exercised here. macOS arm64 remains untested.

## 5. Generated grammar comparisons

`oracle/grammar.rs` links the unmodified crate and adapter side by
side. Each of 1,000,000 iterations from seed `a3d5c98282f11b67`
compares 19 entries listed in the evidence. Cases include nested and
damaged JSON, arbitrary inserted bytes, reply reuse, declared selectors,
native conversions, float formatting and mutated UTF-8 and UTF-16 slabs.
The first mismatch stops the run with the case and input. The generator
observed 586,427 successful parses and 423,529 opened slabs. It compares
errors as well as successes, NaNs by class and other numeric results by
bits, including the sign of zero.

## 6. Wasm32, Pilot and check duration

Compiler 9d7587d8 builds the complete freestanding Wasm32 module.
`oracle/wasm-full.js` runs the whole vector stream, preserving cache
order. Its reference is native64 Rust with explicit 32-bit usize
expectations. Indices above u32 become absent and checked slab additions
can overflow before later validation. There is no independent Rust
Wasm32 execution in this comparison. The four index checks still run.

Pilot now runs the two intact 50,000-member objects with a 200-million
step budget per test and the ordered 800-call sequence in one test with
a 4-billion step budget. The smaller probes remain. All 185,976
operations run on all three arms. The trace overlaps the other batches
and integration, with two slots reserved for Cargo. The check records
each batch duration and rejects fuel exhaustion. The previous 33-minute
writer observation was on the audited build. See research.md for
timings on this build and the scope of the comparison.
