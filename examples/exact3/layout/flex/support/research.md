# Inline support and the cost of a loan

**Type** Research
**Status** Experimental
**Date** 2026-12-15

## Scope and ownership

[observed] The [support interface](README.md) uses separate input
and result slices for each operation. The leaf memo can survive
decline. The absolute path can consume two failed reuse requests and
a busy nested solver, or request three successive measurements. The
differential observes the pinned Rust path before substituting the K
implementation. In the linked run K issues each request. Rust owns
the storage behind API resources and applies arena and cache actions.

[observed] The cold path uses a private scratch constructor in the
copied API for sampling and timing. The observer exports raw scroll
bounds without changing the decision. The production API and flex
tests in the pinned tree remain unchanged. The native integration
control makes the generated binding return early on its group calls.
The positive run has to pass and the early-return run has to fail.

## Timing design

[observed] Run `./support/check.sh bench`. The line driver resolves
3,072 copies of 64 items with mixed growth, shrinkage and clipping.
The absolute driver validates and publishes 256 parents with 24
children each and releases the results. It checks the 19,200-unit
charge. Both drivers compare checksums before measuring. The third
driver is the original share_edges example. It exercises a complete
frame and has no guarantee of stressing these helpers on every row.

[observed] Each release build uses the pinned Cargo profile. The
shipping arm keeps the original Rust bodies. The matched arm uses
the same K core as the linked arm and Rust support. The linked arm
adds K support. The three binaries include their actual projection
costs. Four warmups precede 20 pairs in rotating order, with a second
shipping run in each pair. Elapsed times include process startup and
wait4 reports peak resident memory. The figures below list shipping,
matched and linked medians in that order. Brackets are the sixth and
fifteenth ordered ratios, a distribution-free 95.9% interval for
the median under independent pairs. Shared load can correlate pairs.

| Driver | Median ms | Linked / shipping | Linked / matched | Control / shipping | Peak KiB |
| --- | --- | --- | --- | --- | --- |
| simple_line | 5.391 7.807 18.057 | 3.420 [3.114, 3.537] | 2.337 [2.207, 2.444] | 1.003 [0.949, 1.050] | 2432 2464 2640 |
| absolute_layout | 2.615 2.535 4.473 | 1.746 [1.640, 1.816] | 1.802 [1.712, 1.852] | 1.008 [0.921, 1.062] | 4448 4480 4584 |
| share_edges | 13.996 16.491 16.886 | 1.140 [1.081, 1.241] | 0.992 [0.939, 1.039] | 0.969 [0.925, 1.033] | 3960 3968 3984 |

[observed] The [samples](oracle/support-drivers.csv) cover the final
source with K slot initialization and the inline solver selector.
Checksums were 16434823952695867206 and 7250383992498447360. The
backing item and line cost 216 and 88 bytes each on this host in
all arms. The line adapter additionally projects 3 + 13n words,
3,340 bytes at n = 64. The two special drivers have image sizes
511,376, 528,320 and 545,120 bytes. The corresponding edge images
are 948,368, 965,952 and 999,424 bytes. Both special drivers
regressed against both baselines. The edge comparison against
matched Rust includes a tie and the shipping comparison regressed.
Keep Rust.

## Where to spend the next profiling pass

[inferred] Factoring the hot loop into one immutable slice and
one mutable slice expresses the two loans directly. The Rust driver
must materialize them on every call, while Rust resolution walks
its items in place. Compare a persistent column buffer in a fully
K-owned frame with a Rust implementation using those same columns.
Record allocations and bytes projected as well as wall time to
separate the cost of the representation from the cost of rounding.
The integrated comparison still needs the shipping control.

[inferred] Empty rows and optional dimensions are straightforward
in K. Numeric subscripts are the difficult part of checking whether
a request is allowed to overwrite its inputs. A high-half-only epoch
difference and a line reusing dirty backing made useful checks.
The [record array proposal](../record-arrays.rfc.md) would allow
field names at the call boundary without adding mutable aliases.
Before changing the language, profile the existing alternative of a
single large loan with one owner and disjoint immutable inputs.
For absolute children count repeated length resolution across
request boundaries and compare against retaining only resolved
edges and min/max bounds in private scratch.

[observed] Splitting the slot replay out of the dispatcher resolved
a Lean cutpoint failure. Making cursor updates unconditional before
checking status also made stuck mutations easier to detect. The
second run caught the ignored credit failure with a rounded
i64 maximum. The sampled height condition now includes a fixed
but indefinite width, which exposes treating a non-ratio height
as if it depended on width. See [remaining equivalences](mutation-survivors.tsv).

Independent review seats for Astra 6.3, Fable and Neon remain open.
The lane prohibits reviewers and remote commands. This study has
no independent sign-off or adoption decision.

[observed] The [staged audit](oracle/kmutate.tsv) sampled 400 changes
on the corresponding positive checkpoints, 40 per implementation
file. The checks rejected 393. Seven were equivalent across six
distinct keys. Two bit tests in the same height proof share the
file, line and operator pair. The summary now counts both. A direct
ABI test checks the last inline grid-lanes tag and the first table
tag, which the natural absolute examples did not distinguish.

[observed] The [gate](evidence.json) approved 1,588 of 2,504 sites
on each target with 916 residual. The observer passed 77 tests and
produced 35,400 distinct projections across 40 operations. All 441
native test blocks and the Wasm stream agreed. All 54 targeted
changes were rejected. Linked flex passed 67 release and 68 debug
tests. Skipping the group failed at fx_s_only_abs. The block suite
passed 155 with 20 ignored. These results support rung 3.
