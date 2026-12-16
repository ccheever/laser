# Runtime replay findings

## What the comparisons establish

The original fixture modules contain 72 tests. Their two support files
have no standalone test functions. The harness redirects observation
sites in scratch copies, links the original Cargo libraries and records
666 JSON lines in test order. This includes raw source, file maps,
ordered errors, encoded plan lengths and SHA-256 digests, text results,
graph and selection loans, command payloads and proof text. The second
harvest uses the adapted libraries and must match every byte. The
original binaries also run separately, with byte comparisons of all
contract/cli/tests Rust files before running them.

All 72 test names contributed source text. The 305 lexical records use
the syntax group's Rust oracle and binary format. The check regenerates
their bytes against the pinned library before replay. Repeated inputs
remain separate. The Wasm runner checks the status and the returned
boolean of every exported fixture. Two helper tests from the joined
projection source are native-only.

| Replay | Per K arm | Wasm | Operation checked |
| --- | ---: | ---: | --- |
| Lexical | 305 | 305 | Tokens and lexical diagnostics across the seven case modules |
| Scene | 34 | 34 | One real revision, 32 seeded revisions and loan refusals |
| Preorder | 203 | 203 | 202 real forests in reverse storage order and a boundary test |
| Lookup | 237 | 237 | 202 ordered snapshots, 32 seeded snapshots and three boundary tests |
| Cycles | 7 | 7 | First recursive site and exact diagnostic text or success |
| Projection | 25 | 23 | Device declarations serialized to JSON and two producer tests |
| Selection | 28 | 28 | Base table and guard document to exact sealed XST bytes |
| Engine | 168 | 168 | 78 boots, 13 resizes, 63 dispatches, five actions, seven root names, a drain and a refusal test |
| Driver | 1 | 1 | Text stage transitions and refusal after each prefix |
| Total | 1,008 | 1,006 | Optimized native, ASan/UBSan and Pilot all agree |

## Ownership and remaining work

The driver group currently contains only its ledger. The local
cli_runtime_compile stand-in asks the lead's cli_compile_begin and
cli_compile_resume for the next operation. It reconstructs the small
successful prefix and discards the private record. Rust retains the
file through successive callbacks, including the discard of warnings
from vars. K owns pass order and the terminal state. Rust still does
the outer parse, expansion, semantic analysis, lowering and most path
work. The checks compare plans by encoded length and digest. They
cannot establish a K implementation of every Plan field.

Sibling projection, proof and locations joins supply the K JSON writer,
Lean emitter and selection operations. The standalone table replay
starts with a supplied selection document. The original tests also
exercise K mapping and document construction in the adapter. The
function graph replay gets a borrowed expression walk from Rust. K
chooses whether and where to report recursion.

The engine consumes the published snapshot and viewport K routines.
K quantizes constraints, selects names, maps view IDs, chooses delivery
results and decides if draining is available. Typed Rust rows provide
the live target, committed values and actual command list. Rust still
executes handlers, maintains session state and computes layout.
K walks the style tree with a local arena stack. Rust resolves wire
IDs into storage indices and packs the typed properties of the rows
in the order K requests. K then returns the matching IDs and the first
text span. The scene query follows region links on a borrowed
revision. It is replay-only. A Rust result used to supply a producer
completion gives no evidence for the implementation of that producer.
The full suite therefore cannot confer production ownership here.

Vendor contains byte-matched subsets of base 007, contract/syntax,
contract/types, engine/core, engine/core-engine/snapshot and
engine/core-engine/viewport. Staging selects the single bounds
constant from core/types, joins private helpers and removes redundant
ABI exports from the embedded syntax base. The original copies remain
unchanged. check.sh build also succeeded in a fresh output directory
with RUST_TREE pointing to a nonexistent path.

## Strength and limits of the tests

The lookup generator ran one million seeded inputs, including all
single-byte tags, empty keys, control bytes, combining characters,
multibyte text, malformed UTF-8, absent rows and duplicate keys.
Rust and native K agreed on 644,862 successes, 214,619 short buffers
and 140,519 invalid keys. These counts concern the local key reader
only. There is no new parser here. Upstream parser coverage belongs
to the syntax provider.

The second generator compared one million forests. It recorded
808,198 complete traversals and 191,802 short buffers. Separate cases
exercise a chain of depth 100,000 and a row of 100,000 roots. A child
reference can be unresolved, which skips that edge. Out-of-bounds
offsets, short slices and a cycle exceeding the node count are
refusals. The K tests cover these cases, including a malformed edge
range with no output capacity. They also check exact text limits and
the ordering of UTF-8, length, missing-key and output refusals. Heap
exhaustion during an arena push was not induced.

The mutation runner used seed 1, two workers and a maximum of 40 changes
per file. It checked the committed answers first on Wasm and then on
all three K arms for survivors. The receipts include hashes of the
staged modules, tests, runner and compiler pin. All 40 preorder and 40 lookup changes,
39 of 40 scene changes and 21 of 28 driver changes failed. See
mutation-survivors.tsv for the eight equivalent changes. The unchanged driver and
scene receipts retain the compiler they ran under. A fresh sweep only
runs on a changed digest. The runner includes the joined K sources,
vectors embedded in tests, mutation command and executable test scripts.

## Runtime controls

The first control returns an error before each observed native binding
in turn, including those from sibling groups. The test must report a
contract violation. Separately, the challenge build discovers the K
call sites installed by this group and changes a successful result at
each one. Only the control build contains the stock Rust alternative.
The normal call must expose the defect. The alternative calls K, discards
the result and executes the original Rust function body. It must fail
that same defect-detection check. This gives a distinct witness for
each of the action, slot and derive uses of the same name query.

The first run found a real weakness in the controls. A bad
ce_dev_style_snapshot_map_back result did not break the original
assertions. On node dispatch failure the Rust runner retried the
event by test ID. The same applied to ce_dispatch_node_event.
The revised check compares the runner records before this recovery.
Both changed results altered 63 records each. For both, the stock
substitution restored all 666 observations. The other nine changes
failed original Rust tests directly. These controls are limited to
the eleven local call sites and the bindings the tests reached.

## Timing and memory

The revision has eight rows and eight child IDs. Both implementations
read the same 224 bytes of input and write 12 bytes of result. There
is no per-query heap allocation. These are payload sizes, excluding
ABI frames, compiler temporaries, the Rust runner and revision setup.
The timing includes the generated boundary and identical result checks.
One warm-up pair precedes seven alternating pairs of one million calls
each. Median elapsed time was 2,931,917 ns for optimized Rust and
3,655,292 ns for K, about 24.7% slower on this host. Raw measurements
are in oracle/bench.csv. This small query gives no whole-CLI timing or
memory estimate. The adapter materializes preorder and name vectors on
each call, which would be costly on large trees.

## Integration history

The first suite run lacked EXACT_ROOT. CLI subprocesses reported that
the binary was outside an Exact3 checkout. That stock run had 191
failures. The adapted run had 192 plus a rustdoc import failure.
The additional failure was in growth.rs at line 321.

```text
8x composed uses took 9.68x CPU time (14.342709ms -> 138.897209ms), exceeding 9.2x linear ceiling
error[E0432]: unresolved import `projection`
```

The check sets EXACT_ROOT to the same scratch tree in both runs and
passes the CLI libraries to rustdoc. It leaves the growth threshold
unchanged. The corrected comparison matched by name with 120 failures
and a reproducible stack overflow on both sides. Recovery enumerates
the it binary and invokes every unreported test with an exact filter.
It retains the failed process status. See BLOCKERS.md and evidence.json.


## Checkout verification

The audit used commit 9f5069ed32. It extracted the output of
`git archive HEAD` into a new scratch directory and ran the group
check there with LANE_ROOT unset. RUST_TREE named the pinned reference.
Cargo reused compiled dependencies. The group received a fresh staging
directory. A separate empty build target with both RUST_TREE and
LANE_ROOT unset produced all eleven native libraries and ran the scene
benchmark.

For each of 68,885 files and symbolic links, the archive check hashed
the relative path, mode and SHA-256 of the content or link target in
sorted path order. The SHA-256 of the manifest before and after was
`6ccde30ab2562699f453f1b38553cd5c694fe95439065d0802ca04e40f859acd`.
The group runner staged its live evidence and all generated data under
CARGO_TARGET_DIR. The verified evidence and timing samples were then
copied into this group for review. Native execution was on Darwin arm64.
There was no Linux x86-64 host in the lane.
