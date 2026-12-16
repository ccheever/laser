# Publication and resident state

**Type:** Research
**Status:** Experimental
**Systems:** Exact3, Interop, Verification
**Author:** Codex
**Date:** 2026-12-15

## URL scheme

[observed] See [the first measurement](initial-scheme.json) and the workload
in README. Fifteen paired batches follow one warmup, 250,000 owned
strings per arm. rustc -O compiles both drivers and the unchanged private
Rust function. K uses a release archive with Lean. Medians were 49.88 ns
Rust and 71.31 ns K. Median paired K change was +61.82% (95% bootstrap
interval +17.01 to +73.70). Repeating Rust gave −0.50% [−12.58, +16.46].
Both peak process RSS medians were 2,703,360 bytes. This includes process
startup memory and does not measure individual allocations.

[observed] On the expanded [archive](benchmark.json), Rust took 81.59 ns,
K 111.56 ns. Median paired change was +25.19% [−6.99, +140.37]. The Rust
repeat moved +11.78% [−48.25, +30.26]. Median peak RSS was 2,703,360
and 2,686,976 bytes respectively. Machine load dominates this comparison.

[inferred] A UTF-8 scan and two output passes buy exact refusal without
writing into a short loan. Rust takes validated text. Investigate a
single-pass fast path with sufficient capacity during integrated profiling.
Delayed separators simplify the trailing run.

## Recursive directory operations

[observed] A single nonrecursive K driver owns request order, path
component offsets, self-copy checks, descent depth, byte totals, failure
selection and cancellation. Each request consumes a serial. A stale
completion must leave the job unchanged. File descriptors, directory
entries, native path joins and cleanup of suspended streams remain host
responsibilities. The copy operation reads file_type without following a
link. The Swift scan checks byte validity before dot filtering. Directory
size checks follow directory links as the reference does. The three
policies cannot share a single cached type answer.

[observed] [Warm directory measurements](walk-benchmark.json) include the
Rust host driver. Medians were 3.391 ms in Rust and 3.550 ms through K.
Peak RSS was 2,867,200 and 2,916,352 bytes. Median paired change was
−17.12% [−26.22, +2.20], with a Rust repeat of +10.55% [−5.26, +29.90].
The median of ratios and ratio of medians have opposite signs. Directory
cache state and interleaving are uncontrolled beyond warmup and order
rotation. A second measurement needs a quiet host. Investigate avoiding
the extra host-side copies of file_name before optimizing the K loop.
No parity or adoption claim on either workload. Keep shipping Rust.

## Publication and admission

[observed] Base snapshot 007 supplies JSON tokenization, string quoting,
UTF-8, decimal formatting and byte search. The private manifest node
index stores end-of-subtree offsets. The ordering group's launch oracle
suggested using the serialization of a typed Value as the input. It
already has unique keys. No equivalence is claimed for free-form JSON
with duplicate keys. The last byte of an incomplete array must return
the parser error before appending another node. A disabled EOF check
initially consumed memory without progress. The production reader now
bounds the node count by the input length.

The stamp directory contains unchanged upstream sources. A checked
projection selects the four helpers reachable from info.lsrk. The copy
renames ast_eq to avoid a collision with a sibling's private helper.
The field tape keeps a zero-length string separate from an absent field.
The typed bridge reuses selection from K and lends existing font rows
to the host. The byte renderer consumes length-prefixed font names.
The product writer accepts ordered ledger keys, emits pretty JSON in
declaration order and refuses before writing an undersized destination.
A practical limitation remains for oversized concatenated loans and their
escaped text. The adapter has no streaming path beyond u32 lengths.

[inferred] The implementation can spend more memory than serde on large
inputs. It retains the serialized manifest, an index, decoded strings,
scratch, ordered fields and final bytes at once. Product encoding allocates
a private arena and a worst-case escape buffer. A segmented writer with
a direct destination when enough credit is known could avoid the final
copy. No separate allocation or timing result for manifests, admission
or a complete build. A lock token expresses intended transfer. A copyable
shared row by itself cannot enforce exclusive authority over the OS lock.

[observed] Preflight and launch consume status and return action numbers.
K orders faults by provider and original index. The first original error
is retained separately from the located diagnostics for the multi-error
case. The private tests exercise stale jobs, exact and short credit, worker
refusal, conflicting flags and rollback. These tests are not a complete
Rust trace oracle for every provider failure. The prebuilt group now supplies an isolated stamp state machine.
Its live compiler, assembly and signing providers remain in Rust. The Apple admission group's policy
for admitting an existing product differs from resident plan inspection.
This lane implements the latter in jobs.lsrk. The source-name decoder and
link-map reader come from the selection and symbols groups in the lead
join. The suspension fixture uses the published Apple images owner,
including its unchanged adapter. No native lifecycle implementation is
claimed here.

## Review

The assignment bars reviewers and remote commands. Astra 6.3, Fable via
Claude CLI and Neon via OpenRouter remain open. All assessments here are
the author's. The group directory is the only allowed research location.
No language change is proposed. Explicit edit parameters, a bounded
parser loop and a persistent job suffice for these sections. The host
protocol is verbose, especially around cancelling a descent. A structured
scoped directory operation would be useful for future study.

## Evidence and exclusions

[observed] The release group archive approved 931 of 1,468 sites. The
portable test module approved 1,646 of 2,258. The lead's native join
approved 17,123 of 26,807 across 510 files in 15 groups. The test module
ran 301 named cases on native O3, native ASan and UBSan, Pilot and Wasm.
Rust supplied 52 schemes, 13 destination predicates, 66 manifest and
plist cases, 105 marker probes and 16 pretty-product records. The typed
bridge reused 23 of those plist cases. The remaining 26 are private checks.

The mutation set refused 279 of 280 sampled changes across seven files
with no timeouts. A first pass missed the Z endpoint of ASCII folding.
A new boundary test refused that change. The remaining equivalent mutation
is explained in mutation-survivors.tsv. These samples do not establish
exhaustive branch coverage. The branch and vector hashes are checked
before replay. The stamp projection was also swept separately.

[observed] Clean stock and the combined K adapter both passed 423 library
tests and failed the same Swift line ceiling. Both passed 44 dependent
tests and failed on the missing design recovery diagnostic. The first
stock attempt had the same test name but a different cause. Creating the
oracle example during the test changed its input snapshot. Re-harvesting
first and testing a stable copy reproduced the linked diagnostic. Check
both the names and the failure text. A previous image adapter's generated
include also survived a scratch reset. Updating the restored generator's
timestamp forced Cargo to regenerate the stock include.

The linked group replays both suspension files with the images adapter.
The three cases cover a foreign ticket, a held reply and a committed
revision. Separate K link-map probes exercise both carrier symbol cases.
The third ordinary carrier pass exercises the Rust statistics helper,
so it has no K credit. No network sessions or simulator launches were
attempted. A stock-matched failure is still a failed Rust test. No row
claims a full runtime bypass audit or rung 3.

## Later integration

The joined library and SDK comparisons used the 510-source graph from
the first integration base. A later merge added the prebuilt group and
expanded the join to 664 files in 31 groups. This second native build
approved 22,529 of 33,976 sites. Three direct tests of the new archive
passed. A synthetic new stamp cancelled immediately after claiming a
lock, released it once and refused a stale release. A replacement with
a missing declaration failed before the output claim. The separate
product check requested sharing with and without canvas or world.
These are protocol tests, separate from the original live test runs.

The first SDK run accidentally included the host images test adapter.
The build-record child and all three device cases failed compiling
exact-apple-images, including E0433 for scene::ColourRole. The corrected
driver restores the original crate and reruns the image generator before
cross-compiling. The cold and warm build-record test passed explicitly
on both stock and the linked tool. It tests reuse, rebuilding, record
fields and lock contention. The session and platform objects remain Rust.
