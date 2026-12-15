# Layout warning audit response

The ten source rows cover 3,534 Rust lines. The public calls run through
the generated K ABI. The tests, upstream style and type services, syntax
generation and diagnostics scheduler remain outside this group.

## F1. Five padding tokens

Added the exact top-level column with width `100%` and padding
`0 1px 0 1px 0`. Rust emits nothing. With the loop bound changed from
five to four, the focused three-arm replay failed `test_cl_wl_0` and
passed only 16 of 17 tests. The table also includes four and six tokens,
zero and positive sides and several whitespace separators. The
`padding_count` fault in `./check.sh faults` repeats the mutation on
every full run.

## F2. Original CLI tests

The integration step runs `cargo test --offline --locked -p contract
--test it -- fixed_beside:: transform_binding::` twice, once on a
pristine copy and again after replacing all ten modules. It checks every
test name and outcome and requires the K trace to include operations
5, 11, 12 and 16. The CLI covers both fixed-beside and transform warnings
independently of the constructed examples.

All four fixed-beside tests and 36 of the 37 transform tests passed in
both builds. In both, the warning assertion in
`dynamic_transform_values_are_not_rejected_from_their_initial_values`
succeeded, then `transform_binding.rs:630` failed. Runner admission
reported `implement missing format-7 constructs: {"style-binding.computed": 1}`
where the test expects a message containing `style.overflow_x`.
The engine's own `core-plan/src/tests.rs` documents the computed-style
refusal for open overflow. The gate records the failed test in both
results and rejects any other failure, changed outcome or different
panic site or message. No test is edited or skipped in these modules.

## F3. Drag style decisions

Operation 16 returns inherited ordinals followed by direct non-class
ordinals. The adapter passes the attributes in that order to the existing
grouping and box services. Operation 12 receives raw and available boxed
rows. K chooses the stream, selects expanded properties or fallback
tags, and applies state masks after base properties. Defaults, masks,
eligibility, labels and repair deduplication are in K. The producer
services for class resolution, box transformation, shorthand expansion,
state names, tags and kernel setters remain in their original modules.

The vectors include direct overrides, state overrides, valid transforms
and invalid transforms. `drag_order` and `drag_stream` separately change
the direct-class filter and the stream choice. ABI bypass tests cover
both operations. The generated order comparison labels each source
occurrence and invokes Rust's original private `transform_drag::rows`
through a test-only bridge.

## F4. Generated comparisons

The default check now runs `oracle/readers.rs` after removing the
capture redirects. Seeded generators exercise every operation other
than the multiplier, which has its own generator in `oracle/generated.rs`.
They vary CSS tokens, Unicode spacing, relative and absolute lengths,
keywords, spelling, templates, class rows, guard inputs and key names
with embedded hashes. The comparison checks ordered diagnostic bytes
and source coordinates or the exact reference ordinals and value bytes.
A discrepancy includes the operation, sequence index and input bytes.
The gate requires a million comparisons and at least one nonempty result
for each operation. See `rung2.readers` and `rung2.generated` in
[evidence.json](evidence.json). Malformed projections exercise the
private transport because Rust's public visitors receive typed trees.

## F5. Border and duplicate handling

The border scan advances its input by the token end at each step.
It still checks the first width and scans past a recognized style for a
later `none` or `hidden`. The reader test compares four increasing lengths
through 160,000 tokens with Rust. Timings are in [research.md](research.md).

Warning sites and drag repairs now use per-visit hash buckets with
linked overflow entries. A hit checks the complete span and code and,
where present, the target name. Output follows visitor order. A private
test forces collisions in a single bucket and checks repeats and
distinct keys. The expected lookup cost is constant for well-distributed
keys. Adversarial collisions can still cause long chains.

## Additional mutations

`./check.sh mutate` runs kmutate on each of the 15 implementation files
with seed 2401 and four changes per file. Each trial joins the changed
source, builds it with Lean and, if it compiles, runs the committed
vectors and private checks against that copy. The first run left 11
survivors. New cases cover empty membership, bare control defaults,
multiple scrollers and the initial header, indirect and non-path list
receivers, missing ternary children, flex overrides, relative bounds
and guarded transform indices with a competing sibling.

The [final sample](oracle/kmutate.tsv) has 59 refusals and one
[equivalent early return](mutation-survivors.tsv). Three range edits
produced invalid `..<=` syntax in geometry, rows and tree. The separate
`./check.sh faults` run requires a wrong answer from each of 21 compiled
changes on all three execution arms. Both the audit's five-token
mutation and the two drag mutations failed that comparison.

## Reproduction

A fresh archive of f06656a63 passed `./check.sh` with the Update 5
compiler 91ed8193 on Linux x86-64. File contents, modes and symlink
targets compared equal before and after the checks across 49,096
entries. The traces and counts in [evidence.json](evidence.json) come
from that run. The two CLI modules made 8,474 calls to all 14
operations, including 38 fixed-beside, 200 owner, 200 drag and 892
drag-order calls. The ABI comparison failed as required when each
of the 14 operations was independently bypassed. The comparison gate
passed with the same single CLI failure on both builds as detailed in
F2. macOS was unavailable.
