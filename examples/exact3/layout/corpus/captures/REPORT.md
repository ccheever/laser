# Browser and capture group

## Coverage

Three partial paths have evidence at rung 2. That is 906 source lines
and 214 test lines. Rungs 0, 1, 3 and 4 have zero paths and zero lines.
The original Rust files and tests stay unchanged in the reference.

| Pinned Rust file | Lines | Evidence | Open work |
|---|---:|---|---|
| browser.rs | 393 | K child state, declaration indexing, JSON event and frame codecs | Live scripts, Rust I/O diagnostics and Value conversion |
| captures.rs | 513 | K command scheduler, LcCapture index, LcFrame lists, regeneration, paired reads and writes, rotation and drift | Shared 32-byte digest guard, OS diagnostics, oversized file pairs and live observations |
| captures_tests.rs | 214 | Six unchanged tests passed offline and the seventh passed separately with synthetic data | Real measurements for the live rotation case |

The K group uses base 007 and the existing frames, styles and generator
interfaces. The shared digest guard discrepancy and local span writer
are documented in NOTES.md. No fixture or compiler change is required
to run the offline differential.

## Checks

The full command is `./check.sh`. See evidence.json for the pins, inputs,
commands and result counts. The benchmark has its own `./check.sh bench`
command and paired raw samples in bench.json.

- Compiler 3214567e and Rust 1.100.1 produced 487 records. All 526
  tests passed on native O3, ASan/UBSan, Pilot and Wasm. Lean approved
  3,501 of 5,437 sites on native and default-stack production Wasm,
  leaving 1,936 residual. The replay Wasm build had 4,457 of 6,455
  approved and 1,998 residual.
- The joined production build used the lead's manifest order, shared
  modules and bytewise deduplication. Both targets built with 190
  sources, 11,167 of 15,256 sites approved and 4,089 residual.
  Both the standalone and joined Wasm modules read 19,000 rows and
  issued one request per corpus on the default stack.
- Eleven million seeded comparisons include the same million frame
  inputs through both the bounded and windowed readers. Both produced
  830,859 refusals and 169,141 successes matching Rust. K consumed
  4,294,967,306 bytes in a separate test that reused a buffer of zeros
  and used a shorter equivalent Rust control. Seven Unix temporary
  names, 19,000 document keys, 9,500 development rows, 952 rotation
  selections and 14 scripted child traces matched.
- All 27 runtime skip probes and 27 separately compiled discard probes
  failed as required. Source checks rejected 27 skip edits and 27
  discard edits to the installed forwarding code.
- All 52 targeted mutations failed their witnesses. The 14-file
  kmutate sample refused 55 of 56 with zero timeouts. The equivalent
  browser guard is documented in mutation-survivors.tsv.
- Synthetic release CLI runs matched 362 requests, the initial drift
  report, 28 files containing 19,000 rows and the subsequent successful
  recapture of 608 documents at rotation 31. Only private copies were
  rewritten. This check uses generated rectangles and no live Chrome.
- Nine 2,000-iteration codec pairs gave medians of 167.4 ms for Rust,
  161.8 ms for its control and 92.6 ms through K. All median process
  peak RSS readings were 22,806,528 bytes. See research.md for noise.

## Integration blockers

The original and K-backed locked release runs each returned Cargo exit
101. Corpus had 304 passes, one failure and 130 ignored tests. Parity
had 161 passes and 39 ignored tests. Its 53 K page calls exercise
box_page.rs. The corpus binary has no Cargo dependent that calls
captures. No rung 3 claim follows from a matched upstream failure.

The failing test was
`controls::paragraph_edges::paragraph_edges_match_the_browser`.
The two diagnostics matched exactly.

```text
controls-paragraph-line-edges-differing.tsv is not the list the controls give; refresh it with EXACT_CONTROLS_REFRESH=1 and read the change
not kept: 8 rows
nested 2 space continues false Rtl BreakSpaces 30px	1 pieces 3 2
nested 2 space continues false Rtl BreakSpaces 40px	1 pieces 3 2
nested 2 space continues false Rtl BreakSpaces 50px	1 pieces 3 2
nested 2 space continues false Rtl BreakSpaces 80px	1 pieces 3 2
nested 3 space continues false Rtl BreakSpaces 30px	1 pieces 3 2
nested 3 space continues false Rtl BreakSpaces 40px	1 pieces 3 2
nested 3 space continues false Rtl BreakSpaces 50px	1 pieces 3 2
nested 3 space continues false Rtl BreakSpaces 80px	1 pieces 3 2
kept and gone: 0 rows
```

The pinned fixture must stay untouched. Five browser tests and the
rotation recapture test require Chrome 156.0.8078.4 and Ahem.ttf.
Neither asset was configured. The missing live environment prevents
full test replay. See the lane BLOCKERS.md for the compiler diagnostics
and the 32-byte digest span request to the lead.

The unchanged ignored rotation case passed separately with 608 synthetic
documents in 30 batches. See oracle/rotation.json. Its input trace
matches the stock CLI. The live result remains unknown.

The Rust host still owns child pipes, filesystem operations, clock
access and some diagnostics. It converts serde_json::Value and selects
the loaded set. Whole paired files, JSON and rendering still use u32
slices. Oversized messages and non-Unix path conventions remain open.
K now handles a single long frame field across multiple slices. Unix
temporary filenames use raw bytes. See AUDIT-RESPONSE.md for the two
additional filename differences and the five findings.

## Verification notes

The merged baseline initially failed on missing shared generator imports
and then a mutation matching a shared key helper. Adding the missing
imports and scoping fault lookup to this group restored 429 tests and
41 targeted failures. Four additional missed sample faults now have
direct tests. The first Wasm builds exceeded the stack limit. Production buffers were
resized from the measured high-water marks and the test stack was raised.
Two initial targeted witnesses missed their faults and were replaced.
The sample's remaining equivalent fault is listed separately. The
compiler errors and the corrections are in the lane BLOCKERS.md.

In the original lane run the repository gate passed all seven budget categories, 22 regression
tests, issue formatting and 2,305 references with zero errors. During
the first npm run, its default update notifier made one registry GET
for npm version metadata. This violated the network restriction. No
package was installed. The repeat passed in npm offline mode with
the update notifier disabled and zero HTTP fetches in the log.

During the original lane run a brief overlap of two Cargo builds and the mutation sweep left five
compiler jobs active. The peer build was paused until the sweep
ended.

## Audit verification

The audit found stale shared-script hashes and an unsupported zip keyword.
Both prevented reproduction. The integrated preflight now accepts the
current shared sources and identifies the affected script on a deliberately
stale pin. All 39 Python files parsed under the Python 3.9 grammar.
The local interpreter was 3.12.3 on Linux. No Darwin 3.9.6 execution was
available. Build-only mode succeeded without RUST_TREE. An earlier joined
run without fixtures stopped in Node with ERR_INVALID_ARG_TYPE.

The initial replay failed both accepted long frames under the old test
bounds. The two Unix path tests also failed before the production change.
The first new stream sample accepted an invalid-digit change and a scratch
overwrite. An operations change accepted corpus ID 14. New witnesses
refused all three on the repeat samples. Earlier mutation misses and
operational incidents above are from the preceding lane runs.

The lead still needs to update the shared digest guard and include the
six shared source paths in integrated_code. See NOTES.md. The Draw type
is in controls/drawn_flex.rs, outside the three assigned paths.

Two clean local clones ran the paired command successfully. The committed
evidence comes from faafd9176a with a separate build for each discard
control. Both runs used the lane's scratch build cache. Their source,
vector, replay, production build, mutation, suite and synthetic CLI
results matched, including the independent rotation trace.
