# Response to the sites audit

The four files remain complete at rung 2. They account for 1,164
physical source lines and no assigned test files. The unchanged Rust
census prevents rung 3. See [the report](REPORT.md) for the test counts
and [the gate log](evidence.json) for the toolchain and individual runs.

## F1. Missing operations

The admission observer now records all 36 operation IDs. A scratch-only
wrapper exposes each private iterator or predicate that the observer
cannot otherwise call. No original predicate body is replaced in the
observation build. The check compares a digest of every stream, counts
each operation and checks that every committed sample occurs in the
fresh harvest. Both the K tests and the added Cargo test replay the
sample. The Cargo test requires the complete operation set.

| Operation | Rust answer recorded in oracle/probe.rs | Replies |
|---|---|---:|
| 24 | foreground_text, with plain style replies supplied to K | 56,018 |
| 25 | Placeholder writer observed through Site::with_styles | 56,018 |
| 27 and 36 | tags iterator positions, end markers and direct string IDs | 56,537 each |
| 28 | inspect on one binding with a regional callback and no accepting link | 525 |
| 29 | selected_layout_kind under two support configurations | 112,036 |
| 30 | frame_height with and without the port restriction | 112,036 |
| 31 | scrolls_right with its direction cache | 56,018 |
| 32 | native_paragraph and the provider's promotion set | 56,018 |

The isolated inspection projection covers a particular callback
configuration. The private K tests exercise other callback responses,
and the entry audit compares the integrated callbacks and reports.
The observer also creates plans with fractional and whole heights, a
nested Text, a nonliteral paragraph style, a placeholder and a dynamic
choice including td. The corpus now contains 2,587 plans and 2,014,449
ordered answers. Counts by operation are in [digest.json](oracle/digest.json).

## F2. Individual edits

`python3 -B oracle/seeded.py` reproduces the edits in audit order. It
runs an unchanged control before the single edits with the same
joined sources, private tests and committed traces as the non-clock
mutation worker. A compiler failure alone cannot satisfy this check.
The unchanged control passed 32 of 32 tests. Each of the 24 audit
edits failed at least one, as did q01–q03 from the earlier query sample.
See [the individual outcomes](oracle/seeded.json). The following cases address
each previously accepted edit.

| Edit | Distinguishing input in oracle/private.lsrk or the committed replies |
|---|---|
| m02 | Half a pixel as a port and a non-port, then one whole pixel |
| m03 | A control with radio type and switch role, then the role alone |
| m10 | A scoped state reference before and after marking its slot as the route hold |
| m11 | A valid two-node table, then a count of 0x80000000 at the end of the buffer |
| m12 | Regional inline start with a single direction, unthemed and themed |
| m14 | A wrapping style with empty promotions, then a promoted ancestor |
| m16 | A child exactly as tall as the port, then taller |
| m17 | An arm whose first region has kind zero or one |
| m20 | Foreground text beneath a View and beneath another Text |
| m21 | An unfixed td in a closed domain and the fixed case |

## F3. Combined library

The adapter build now adds `sites_committed::committed_replies` to Cargo.
It compares the linked K library with the committed streams, collecting
all differing operation IDs. The audit script links this same Rust test
twice. The clean library passes. With m02, m14, m20 and m21 applied
together, it must fail with exactly 24, 28, 30 and 32. This check is
independent of the upstream census failure. No original Cargo test was
edited.

## F4. Wider sampling

The old committed suite let through 40 of 192 edits in a local wasm32
sweep. That includes all 25 reported in sites, tags and overflow. The
full gate now uses `kmutate --max 24 --jobs 2` on each of eight K
files. The command runs inside the mutated copy and uses the frozen
shared schema from CP_SCHEMA. The original implementation must pass
first. All 192 edits were refused, with zero timeouts. See
[the per-file logs](oracle/mutations).

| File | Previously accepted | Added distinctions |
|---|---:|---|
| clock | 0 | All 113 clock vectors still run for each edit |
| panels | 1 | Back binding present and absent |
| visibility | 2 | Parent kind and first style key |
| sites | 8 | Definition region, promotion and style guards, section tag, site reply length and content sizing |
| overflow | 6 | Written role, allowed styles, lists and horizontal port eligibility |
| tags | 11 | Conditional descriptions, known margins, direction, arm scope and default side |
| facts | 9 | Table offsets, definitions, slots, handlers, state, components, enclosing row and literal lookup |
| query | 3 | Empty reply buffer and height queries with both port flags |

Two sampled changes on the same ink-style line initially survived the
new tests. The K case now checks the entire 256-bit style vocabulary,
two unknown IDs, the plain-style override and the unwritten case.
The new diagnostic literals changed the query sample. q01–q03 in the
audit script retain its original three survivors. A further exact-size
default reply mutation exposed a missing capacity boundary. Seven,
eight and more than eight words are now tested.

## F5. Compiler identity and census

The explicit K_PIN or LASER_PIN now identifies the tool even if a
machine-wide compiler-pin file differs. The check records the executable
digest and both project pins. A bench run with an intentionally stale
compiler-pin also reached the optimized comparison. The Update 4 run is preserved in commit
d812c33a8. It used 9d7587d8, matched all 2,014,449 Rust replies and
exposed the three remaining sampled edits documented under F4.
After their repair all 192 edits were refused. During the final
verification the exported compiler advanced to Update 5, 91ed8193.
The gate uses the exported compiler for the new evidence.

The check retains a nonzero exit when the unmodified stock and
adapter tests fail. The pinned app directories
yield 83 apps and 103 plans. The checked-in census expects 81 and 101.
`python3 -B repro/census.py` isolates the discrepancy.

## F6. Base snapshot

The full vendored text file is from snapshot 006. The gate compares
every vendored base file with every published snapshot and requires
the newest match. This copy matches 005 and 006. Only base_scalar and
base_validate are selected. `./build.sh` uses committed K inputs and
the shared CpSite declaration without reading the Rust tree.

## F7. Variable needle

The dynamic eq_at is supported on this compiler. The K sample compares
equal-length words, changed final letters, a NUL suffix and invalid
UTF-8 on native, ASan/UBSan, Pilot and wasm32. The generated vocabulary
test exercises the same call on perturbed strings.

## F8. Repository gate

The default check now runs `npm run check` at the repository root.
Its exit status and parsed 22/22 count are recorded under rung 1.

## F9. Word oracle

The word ordinal is a projection convention. Its generated comparison
only establishes agreement with the observer. Two additional generated
tests call the original Rust table_part and form_control bodies with
real string pool values. K receives its own word classification, and
the harness compares layout kinds including absence. Each runs on
1,148,576 inputs. The raw byte test compares malformed UTF-8 separately
from the valid strings supplied to the Rust predicates. The generator
also checks the BindingKind, RegionKind and EventKind limits against
the pinned enums.

## F10. Projection cost

Operations 4, 6 and 11 use the requested row and a parent record for
ordinary nodes. Operations 23, 24, 26, 32 and tag processing can use a
dense parent chain. K still computes ancestor, tag and promotion results.
Global scans and paths crossing region arms retain the full projection.
The full native replay also validates its input on every call. The entry
audit and the unmodified suites exercise the adapter. Shared-machine
timings do not isolate the cost of this change.

## Additional observations

* A new invalid StrId case failed against the earlier adapter. Site::control
  now preserves the pool panic for a present invalid ID. The entry test
  compares panic outcomes with the Rust implementation.
* K emits the two literal timed progress keys directly. The private
  tests check their bytes and reject unexpected suffixes.
* The private native_paragraph signature again takes
  `Option<BTreeSet<u32>>`. The adapter translates provider IDs into
  dense rows and retains the presence of out-of-branch promotions.
  K constructs the bitmap and evaluates the paragraph conditions.
