# Collection checking experiment

## Scope

Check the raw declaration, uses and writes before handing the component
to inference. Preserve source identity in every lookup. Foreign member
files can have the same line number as the component. An action binder
must report the result name when the two share an action.

## Authoring and ownership

One nested scan failed cutpoint verification after all three executions
agreed. Factoring lookup and the per-section walk separately let Lean
check each loop. A useful language experiment would retain the loop
invariant at an inner early return. See the parent friction log.
All probes borrow immutable syntax and publish only after success or
a complete refusal. The adapter currently rebuilds the lookup tables
for each question. A retained index in the final shape owner could
remove those copies and make repeated status calls competitive.

The lane forbids outside reviewers. Astra 6.3, Fable and Neon seats
remain open. Performance and adoption remain unresolved.

### Partial baseline through status lookup

On 2f0700f0 with rustc 1.100.1, 21 warm paired samples rotated
optimized Rust, a repeat control and the adapter. The checker fixture
has a named add and a virtualized list. Timings include application
of ABI results. The table records percentage changes against shipping
Rust with 95% intervals, then allocator requests and bytes per four
calls from a separate build. Shipping Rust is also the equivalent
implementation here.

| Sample | Change | Rust | K through adapter |
|---|---|---|---|
| count | +238.15% [237.12, 239.30] | 1 / 106 | 10 / 1076 |
| named add | +5610.84% [5575.25, 5639.73] | 0 / 0 | 36 / 3696 |
| checker | +21.50% [19.59, 24.64] | 2540 / 190452 | 2984 / 234868 |

The full lookup projection makes a particularly poor substitute for
one Rust map query. A retained index must earn back its construction
cost in the integrated comparison. Keep shipping Rust.

## Complete collection experiment

**Type** Research
**Status** Draft
**Date** 2026-12-15

All 30 original test cases run in the installed crate. A second copy
in the harness supplies their input files to the Rust oracle. The
expanded tree has no fixed depth budget in the placement pass. K walks
an event stream and defers rejection of a second placement until the
child computations finish. This preserves the original order, including
conditional arms inside and outside route repeats. A root reference
uses the authored read, even if an instance carries a caller span.

For writes K can request a shadow location or key type, then delegates
one of three distinct field-checking regimes to the record checker.
Each response carries the selected site and full diagnostic. Two
providers can report the same error ID for different conditions.
The oracle verifies deferred field calls against the record provider
and separately compares the complete checker with Rust. The syntax
snapshot supplies the host commands. The nine status spellings are
kept here because the vendored syntax subset omits that table.
All are exercised against contract_syntax::scope::STATUS_CALLS.

### Performance

The [full comparison](oracle/bench-final.txt) uses the same method
as the [partial run](oracle/bench-partial.txt). The full run used
compiler 9d7587d8. The control repeats the same optimized shipping
Rust code. Times include projection, publication and deallocation.
The allocator measures requests, not high-water resident memory.
The actions-only case has no collection declarations. Its allocation
figures cover one check, the other rows cover four calls each.

| Sample | Median and 95% paired interval | Rust requests / bytes | Adapter requests / bytes |
|---|---|---|---|
| count | +243.07% [239.07, 244.94] | 1 / 106 | 10 / 1076 |
| named add | +5815.25% [5797.04, 5894.86] | 0 / 0 | 36 / 3696 |
| collection checker | +41.66% [40.33, 42.88] | 2540 / 190452 | 3208 / 255236 |
| actions only | +4.05% [2.37, 5.90] | 1732 / 166300 | 1752 / 173492 |

Keep Rust in production. Even an empty declaration pass currently
transfers members and actions. Measure a K admission call on lengths
before constructing any rows, then profile the retained shape index.
Compare complete results and allocations again before accepting either
optimization. No ownership checks may be removed for that comparison.

### Language experiment

Consider a compiler diagnostic for combined transient stack use along
statically known Wasm call chains. A large inner buffer passed the
per-function limit, then trapped inside a caller that also used local
storage. The replay generator now sizes its arrays by observation.
A source-level experiment should compare the maximum path on a
nonrecursive graph with linker stack reservation and show the two
largest contributing frames. Recursive paths still need runtime
checks. The existing group failure and corrected replay provide the
negative and positive cases for the compiler team.

### Residual checks and mutation coverage

Native verification of the standalone graph on 9d7587d8 approved
516 of 1,203 sites. The ten collection files retain 474 checks.
Of those, 271 involve arithmetic with wrap or nonlinear bounds,
199 lack a certificate and four involve forward calls. The other
213 are in shared providers. Every residual site keeps its dynamic
check. The earlier run on 2f0700f0 approved 518 sites in total.

The [independent sample](oracle/mutation-audit.tsv) drew up to 40
faults per file. The final probes rejected 374 of 382 with zero
timeouts. See [the eight proofs](mutation-survivors.tsv). The four
range changes leave empty ranges empty, two ancestor checks are
unreachable on the connected instance tree, the placement header
equality has an empty body and a missing owner cannot name a result.
