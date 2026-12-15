# Contract lowering asset study

## Result and limits

The [coverage ledger](coverage.csv) uses the nine paths in the assignment.
The [replay record](evidence.json) includes the exact compiler, Rust toolchain
and source hashes. It counts groups of cases as tests. One invocation can
compare up to eight observations. The test set contains 1,076 Rust
observations plus private K checks for capacities, file requests, cancellation,
repeated publication and rejected edits. The three native arms compare
optimized code, forced checks with sanitizers and Pilot. The Node check
invokes the same exports as a Wasm guest. Host filesystem operations are
replayed as completions there.

The reference harness links the original crate. It compiles private bodies
from the pinned files with capture points for rows, spans and messages.
The Rust SVG and confinement modules run their own tests while recording
observations. The probes include all 326 schema property names, 228 symbol
spellings, source choices, manifest keys, color-profile rows, RIFF fixtures,
OpenType tables and a seeded 32-case axis corpus. Filesystem vectors normalize
the fixture root. The Rust image lookup work observer runs in the integration
suite. Input partitions and exact counts are in the evidence JSON.

The integration workspace replaces the nine bodies, retains the test tails
and uses a separate generated binding crate to keep the lowering crate's
unsafe-code prohibition. The vendored SVG bridge uses the same archive.
The kernel's declaration scope, plan builder, AST producer, theme callbacks
and host descriptors remain external. The adapter has to project Rust
expressions, materialize the resulting lists and apply builder operations.
Only synchronous calls borrow these values. This is evidence for this
group in the Rust pipeline. It does not exercise an all-K lowering job.

## What changed during replay

* A broken font table offset permits a later record. A readable empty table
  ends the search. Checking a length by subtraction avoids adding untrusted
  offsets. The font merge must reconsider a suffix of pinned faces after a
  wider merge overlaps an existing face. Unicode whitespace uses base scalar
  decoding. Width scaling uses a typed f32 constant before rounding.
* The icon reader carries five words per open element. It records the first
  occurrence of a distinct refusal and publishes reasons and fixes in order.
  Target selection replaces duplicate JSON objects and preserves distinct
  origin bits. Confinement retains an opened descriptor, checks device and
  inode, drains short reads and closes on refusal or cancellation. It shares
  Rust's limitation under three concurrent link swaps. The host bridge was
  exercised on macOS, not Windows.
* Newly caught mutations included a wrong fvar tag, package-root selection,
  a style suffix without priority, font extension and source diagnostics,
  WAV step selection, an extra even-odd prefix and malformed icon publication.
  [The sample](oracle/kmutate.tsv) records six seed-1 faults per local
  implementation file. Five equivalent mutations are explained in
  [mutation-survivors.tsv](mutation-survivors.tsv). The sample covers a small
  fraction of the possible edits. It cannot establish exhaustive boundary
  coverage. The regular check separately clones changed functions and their
  transitive callers under unique names, and requires a failing replay for
  each edit. A compiler failure does not count as a refusal.

## Dependencies and authorship

The shared lower prefix supplies the frozen records, foundation byte helpers
and base 005. Extra base modules are in `base.txt`. SHA-256 and JSON
decoding run in K. Plan paths, type declarations and semantics sources,
the SVG provider, its kernel word helpers and exact-num sources are unchanged
copies. The group join reads shared modules from the lead's vendor directory.
The aggregate already injects Plan modules for termination and number
modules for styles. See [assembly notes](NOTES.md) for duplicated inputs. No tables are transcribed
during a K build. `roles.lsrk` carries the schema spelling-to-ordinal table
at the pin. Local `families.lsrk` covers the Forma family list and kernel
token filtering used here. These can move to the providers once those K
interfaces are available.

Cross-file scalar and slice calls suffice for the local ABI. The vendor
graph also passes records and Wasm needs a single input. Joining in manifest
order keeps one declaration for each type. Native declaration imports alone
could not remove this join. A nested replay loop initially produced
`Lean cutpoint check failed` for `cl_assets_targets`. Extracting the origin
description and bounding the cursor let the same checks through the strict
Wasm gate. Eight checker disagreements in base 005 `base_shortest` remain
runtime checks. Approved sites do not prove termination, native code or the
external callbacks.

The first offline Cargo build needed one locked dependency fetch. An
alternative dependent trial passed 20 tests and then failed six engine
census cases. The unmodified reference reproduced the same six failures
with `EnvViewport::resize_with_sample: missing step mapping or named exception`.
The integrated dependent here is `exact-core-eval`. Concurrent oracle and
adapter builds in one Cargo target once invalidated a rustdoc dependency.
The check runs both workspaces sequentially.

## Timing and memory

[Raw pairs](oracle/bench.txt) give elapsed nanoseconds for 200,000 reads
of one three-axis sfnt per column. Rust and K return the same presence
mask and four bit patterns. The order alternates. K includes the generated
call boundary. Neither scan needs a heap. The single process peak includes
both implementations. The shared host, one fixture and combined RSS make
this a baseline only. Repeated packing and linear lookup of names in the
projection bridge are additional costs outside this benchmark.

On macOS arm64 the medians were 1,460,500 ns for Rust and 5,503,167 ns
for K per batch. K took longer on all nine pairs. The combined peak
resident size was 2,031,616 bytes.

## Audit rerun

Compiler 378c10b8 with Rust 1.100.1 approved 2,908 of 4,533 production
sites, retaining 1,625 checks. All 250 replays passed on all three
native builds and in Wasm. The reference includes 101 SVG observations
and 12 face lists. The new cases include truncated paint functions,
out-of-order weights and mixed variable and static declarations. Axis
endpoints come from signed 16.16 fixed point. Their scale cannot produce
a NaN. The checks compare the bits of each present finite endpoint.
The width-scale literal is bound to a typed f32 local.

The ordinary gate rejected all 17 independent edits. The larger mutation
run exposed missing assertions for SVG warnings and distinct reasons,
the four-byte URL prefix, exact profile storage, malformed image ends,
mixed font faces and invalid text in icon errors. Two more edits exposed
a missing test at icon publication. The current tests check each short
loan and verify that failure leaves the header intact. The complete
seed-1 sample of six per file rejected 85 of 90. The five equivalent
programs are listed with their bounds arguments. This sampling does
not prove every possible edit is detected.

The 117 local K functions all have callers reachable from the replay
exports in the joined source. This is a static check. The runtime traces
count actual calls through the generated wrappers. The unmodified aggregate
join stops on a duplicate-path assertion. Removing the seven duplicate
inputs in scratch yielded 117 files. The combined release archive built
with 5,779 of 10,037 sites approved. The group did not modify the parent
manifest or coverage ledger.

The default Cargo suites passed 205 lowering tests and 25 evaluator
tests. The generated entry traces in [evidence.json](evidence.json)
separate these tests from the extra public API driver. The driver compares
the same Rust caller against both libraries. Its 23 observations matched.
The lowering suite entered 29 wrappers, the evaluator eight, and the
supplemental driver 43. Together they entered 50 of 77 wrappers.
The other 27 have standalone replay paths or K callers. Direct entry from
the integrated Rust runs remains unobserved for these wrappers. It includes package confinement,
missing files, native SVG errors, the 64 KiB icon threshold, profile
precedence, encoded font plans and WAV files of exactly ten seconds,
one frame more and eleven seconds. Dynamic application observations
and standalone K tests cover different paths. The traces count calls at
the Rust boundary, excluding K-to-K calls. The three operand limit cases
skipped by default are recorded [separately](oracle/operand_limits.txt).

To rerun the latter after `./check.sh`, use the same target and toolchain.

```sh
export ASSET_LIB="$CARGO_TARGET_DIR/lower-assets"
cd "$ASSET_LIB/workspace"
cargo test --offline --locked -p contract-lower --test operand_limits -- --ignored --test-threads=1
```
