# What to keep from the Rattle trials

[observed] The [control run](control.txt) used the Laser tree at
`e63a207a` on Darwin Arm64. The [method](README.md) fixes the
comparison before timing. [First link](screen.txt) · [Second link](split.txt)
· [Initial memory](memory.txt) · [Second memory](split-memory.txt)
· [Proof runs](proof.txt) · [Installed code](installed.txt).

[inferred] Keep three local techniques, revise two proposals and
withdraw three. These are decisions about the experiments. All nine
LLPs remain Draft. Keep the production compiler, its proof and ABI
boundaries, and the shipping Rust implementation unchanged.

## Decisions

| RFC | Disposition | Result and limit |
| --- | --- | --- |
| [000](../../llp/0050.001.000-consumer-oracles.rfc.md) | Keep independent tests | [observed] Forward scanning caught 12 wrong acceptances a value test missed. The swapped arguments failed 3,584 bit cases and the low-lane-only store mutation failed 896. Skipping the first kill passed. [inferred] Keep the tests, with no new contract syntax or claims about author productivity. |
| [001](../../llp/0050.001.001-checked-loop-guards.rfc.md) | Revise to ordinary source | [observed] The decoder loop with explicit bounds emitted 28 checks across the module against 30 before, 45 forced. Deleting two prefix guards from one reviewed lowering saved one linked branch in `run`. [inferred] Preserve the source example. Hold further work. The diagnostic priced two prefix guards. Remaining indirect checks have no isolated timing. |
| [002](../../llp/0050.001.002-ibex3-speed-trial.rfc.md) | Withdraw the solver replacement | [observed] All tested K schedules passed the result checks. Combining skipping with the proved Arm64 helper saved about 2% against previous exact K in integration and lost 10–11% against tuned Rust. [inferred] Retain the experiments. The K performance ceiling is open. Do not proceed to confirmation. |
| [003](../../llp/0050.001.003-segment-writeback.rfc.md) | Withdraw a verifier extension | [observed] The generated seeded K segment passed all 153 cuts. 120 interior boundaries distinguished stale input from the required carry. [Split.lean](Split.lean) proves the cut and suffix frame in an immutable model. [inferred] No split client needs more. There is no extraction, access or cyclic convergence theorem. |
| [004](../../llp/0050.001.004-writer-publication.rfc.md) | Keep initialized reuse | [observed] Reuse removed all per-function allocations and preserved the frame on failure. [inferred] Keep initialized slices. No spare-storage ABI or full-decoder speed claim. |
| [005](../../llp/0050.001.005-interrupted-owners.rfc.md) | Keep separate regressions | [observed] All 30 request/restart interleavings passed on the generated binding, alongside the existing host tests. The transfer model restores both pointers and contents on cancellation. [inferred] No common suspension facility. Transfer is a synchronous Rust control, with no claim about K move checking or worker lease cancellation. |
| [006](../../llp/0050.001.006-proof-reuse-trial.rfc.md) | Revise to a fixed-model experiment | [observed] Stable local naming isolated provenance churn, including a broken caller. Imports shortened repeat checks but a stale compiled model survived direct replay. [inferred] Hold integration. Keep fresh checking and the stale-object test. |
| [007](../../llp/0050.001.007-installed-calls.rfc.md) | Withdraw a universal installed-call claim | [observed] Both implementations contain reachable requested words. Only the original instrumented build counted as many visits as valid rows. The counter does not identify individual rows. [inferred] Retain the narrow diagnostic. Leave the compiler's caller and link flags false. |

## Where the solver lost

[observed] Each cell below is right time divided by left time, with
a process bootstrap interval. The first image uses the shared pass
loop in [scheduled.lsrk](scheduled.lsrk). The second uses the generated
first pass in [build.py](build.py). The integrated comparison includes
preparation, scratch, all passes, both outputs and PC map through
`black_box` and drop. Shipping uses its own graph. We measured the
liveness portion after analysis has supplied instructions and handlers.
Whole-app execution and downstream code generation fall outside this timer.

| Right / left | Mini React | Dashboard |
| --- | --- | --- |
| Prepared scheduled / tuned | 1.619 [1.588, 1.676] | 1.578 [1.566, 1.588] |
| Integrated scheduled / tuned | 1.142 [1.138, 1.148] | 1.148 [1.145, 1.153] |
| Integrated scheduled / shipping | 0.801 [0.791, 0.818] | 0.795 [0.788, 0.810] |
| Prepared scheduled / previous exact K | 1.059 [1.019, 1.079] | 1.029 [1.020, 1.079] |
| Integrated scheduled / previous exact K | 1.018 [1.015, 1.027] | 1.016 [1.011, 1.023] |
| Integrated tuned / itself | 0.999 [0.996, 1.006] | 0.998 [0.996, 1.000] |
| Prepared guard diagnostic / exact K | 0.971 [0.966, 0.977] | 0.967 [0.959, 0.970] |
| Integrated guard diagnostic / exact K | 0.995 [0.989, 0.999] | 0.993 [0.991, 0.997] |
| Second link, integrated guard diagnostic / exact K | 0.995 [0.986, 0.997] | 0.992 [0.985, 1.012] |
| Second link, prepared split / tuned | 1.780 [1.751, 1.842] | 1.778 [1.734, 1.808] |
| Second link, integrated split / tuned | 1.162 [1.148, 1.177] | 1.177 [1.174, 1.194] |
| Second link, integrated split / shipping | 0.828 [0.818, 0.853] | 0.834 [0.791, 0.859] |

[observed] Of 9,559 and 7,747 row visits, 7,812 and 6,475 met the
adjacent condition on the respective baseline traces. Separating the
first pass changed the K check count from 22 to 81. The split duplicated
the loop and the link also changed. [inferred] Do not assign the timing
difference to check count. The first variant already loses against
both tuned Rust and previous exact K.

[observed] Prepared solvers allocated nothing in the measured region.
K and tuned Rust each made 982 requests for Mini React and 765 for
Dashboard, peaking at 98,400 extra live requested bytes.
Shipping made 1,175 and 904 requests and peaked at 120,560 bytes.
These counts cover Rust allocator calls in the separate instrumented
link. They exclude stack and retained inputs. K requests `no_alloc`.

[observed] The solver uses checked K tails and wrapping pass increment
under a reserved maximum limit. Its generated Rust bindings check lengths
before narrowing and borrow disjoint scratch. The Rust adapter validates
typed graph geometry before the prepared comparison. The integrated Rust
worker uses its private producer's immutable graph. K pays its exported
validation there. The shipping comparator invokes the original function
in an instrumentable copy of the hash-checked analyzer with tracing in
a separate function. Both Rust workers use checked indexing. There is
no matched production fuel limit. The K builds use Lean or the separate
forced-check mode. Clang, the FFI and the host remain trusted.

[inferred] This is a rejection screen. No unseen holdout, relocated noise
control, SIMD ceiling, optimized C control, hardware counters or multi-link
confirmation is claimed. Use those before any adoption decision. Investigate
the cost of repeating validation in a private checked builder first. The
caller owns allocations and preparation. K authoring required explicit
four-lane updates and careful reload of joins after a skipped row.

## What the other controls establish

[observed] [consumers.rs](consumers.rs) uses a forward bit scan, dirty
guards and independent lengths. It omits 2,916 potentially unsafe calls
to the intentionally weakened shape mutant. The single-lane wrong store
here differs from the earlier multi-lane mutant in the research.
[solvers.rs](solvers.rs) compares complete sweep snapshots, an independent
predecessor worklist, and the original analyzer traces on 113 functions.
There are 480 additional seeded graphs and explicit invalid, handler,
dirty, self-edge and join cases. Unrepresentable and arbitrary malformed
raw buffers remain outside the typed Rust comparison.

[observed] The decoder compares fresh and dirty storage at 2,184 short
cases, 8,192 wire and length cases and four capacities per real function.
A full slot loses to an invalid current instruction. Every failed
publication has zero count. The PC-only proxy took 0.750 [0.713, 0.782]
and 0.816 [0.806, 0.848] of fresh time. Reuse retained 8,504 and 8,488
bytes and removed 66 and 47 allocations. No deployed PC-only reader
was found. This surrogate sums every published start.

[observed] [proof.py](proof.py) timed fresh exact builds, diagnostic
recompiles and one isolated recheck per edit. The base proof phase
took 1,921 ms of 2,174 ms. Preparing the model took 1,901 ms. Imported
checks took 624 ms initially and 552 ms on rename. The fresh and imported
clients both refused a requested low-bit flip. Rebuilding a changed
dependency made the same client fail too. The initial phase measurements are single unpaired samples. The diagnostic Clang and dynamic link times are separate reruns,
not additive build phases. There is no frontend/witness generation split.
Importing an object adds trust in its preparation. No verdict enters a build.

[observed] [installed.py](installed.py) used LLVM to read the linked
export and enumerated direct successors. It rejected dead words, an
interior entry, an unresolved edge, indirect transfer and changed register
in offline records. Both optimization levels passed the result checks.
macOS denied noninteractive debugger access. Separate instrumented links
recorded 0, 0, 1, 2 visits for lengths 0, 3, 4, 8 and 0, 0, 0, 1 for
the specialization. This is no trace of the timed image. The reader
trusts LLVM and does not establish feasibility, argument identities,
ABI correctness or the absence of a bypass.

## Tests prompted by the implementation review

[observed] [Astra](../../llp/reviews/0050.001-rattle-implementation.astra.md)
and [Fable](../../llp/reviews/0050.001-rattle-implementation.fable.md)
questioned the conversion of the shipping return type. [Neon](../../llp/reviews/0050.001-rattle-implementation.neon.md)
also questioned how much of the difference comes from the builder.
The first link lacked the decoder proxy added in the second. I repeated
both schedules in [one image](paired.txt) with [separate memory counts](paired-memory.txt).
The following ratios use the same estimator as above.

| Integrated right / left | Mini React | Dashboard |
| --- | --- | --- |
| Scheduled K / tuned Rust | 1.130 [1.115, 1.146] | 1.126 [1.115, 1.143] |
| Split K / tuned Rust | 1.142 [1.130, 1.172] | 1.129 [1.126, 1.165] |
| Scheduled K / Rust with geometry validation | 1.109 [1.105, 1.123] | 1.101 [1.097, 1.118] |
| Tuned with / without geometry validation | 1.029 [1.026, 1.060] | 1.026 [1.016, 1.029] |
| Scheduled K / native shipping result | 0.830 [0.804, 0.886] | 0.788 [0.780, 0.799] |
| Converted / native shipping result | 1.001 [0.997, 1.018] | 1.004 [1.000, 1.037] |
| Propagate incoming / after changes in K | 1.015 [1.010, 1.021] | 1.018 [1.013, 1.028] |
| Propagate incoming / after changes in Rust | 1.001 [0.995, 1.007] | 0.994 [0.992, 0.998] |

[inferred] Keep Rust. The changed builder, representation and checks
prevent attributing the shipping comparison to K. Native results here
reach a compiler black box. Downstream VM cost remains open. Validation accounts
for part of the difference. The scope of the remaining opportunity is
open. Tracking just incoming changes preserved convergence and partial
states but failed to save time in this K schedule.

[observed] In the [additional control link](controls.txt), the
[handwritten C worker](worker.c) with validation took 1.063 [1.060, 1.069]
and 1.064 [1.060, 1.067] of validating Rust time. Scheduled K took
1.042 [1.039, 1.045] and 1.039 [1.038, 1.041] of C time. Both comparisons
include preparation. C uses private exclusive destinations backed by
disjoint Rust vectors. It relies on the checked Rust graph for every
unchecked index. C and K lack the Rust link's cross-crate LTO. The C
control has no machine proof or admission claim. [Allocations](controls-memory.txt)
matched across these arms. [Address and undefined behavior sanitizers](audit.txt)
passed on the separately compiled C objects. Inline assembly and host
Rust are outside that instrumentation.

[observed] Forcing checks in scheduled K took 1.103 [1.098, 1.108]
and 1.103 [1.099, 1.123] of normal integrated time. The forced solver
has 537 instructions and 116 direct branches against 291 and 59.
The split variant has 498 and 102. The Rust expert symbol has 403
and 63, excluding its adapter. Static counts include cold code.
The [audit](audit.py) also counts stack references and 16b or 2d
mnemonics. Neither is a measure of dynamic spills or vector throughput.

[observed] Duplicating the pass grew total check sites from 70 to 127,
but approvals fell from 48 to 46. The generated C now has 64 explicit
bounds trap returns against 21. Constant lane checks increased from
16 to 40. The [linked exact solver](installed.txt) lost the compare
and low branch immediately before the two input address additions
in the prefix diagnostic, yet total direct branches rose from 58 to
60. The original loop guard measurement does not price indirect checks.
The forced arm measures the benefit of checks already discharged.
The remaining headroom is unmeasured. In the separate PC-list proxy
the ordinary bounded loop took 0.937 [0.926, 0.961] and 0.946 [0.923, 0.964]
of the old loop with the same initialized storage. Neither proxy has
its own relocation or repeat noise control.

[observed] Fable suggested combining the proved step and skipping.
I changed the zero scan to an OR reduction, then used the checked
inline step on each computed adjacent row, preserving public checks
and reloading joins. Both arms passed the snapshot tests. Results
below are within their own links. The reduction and combined links
have the same allocations as the original schedule.

| Right / left | Mini React | Dashboard |
| --- | --- | --- |
| [Reduction](reduce.txt) / tuned, integrated | 1.110 [1.089, 1.142] | 1.111 [1.107, 1.128] |
| [Combined](combined.txt) / tuned, prepared | 1.365 [1.362, 1.374] | 1.337 [1.330, 1.360] |
| Combined / tuned, integrated | 1.105 [1.100, 1.111] | 1.104 [1.101, 1.109] |
| Combined / prior exact K, prepared | 0.884 [0.883, 0.887] | 0.876 [0.872, 0.881] |
| Combined / prior exact K, integrated | 0.980 [0.977, 0.982] | 0.976 [0.971, 0.981] |

[inferred] The combination is useful to retain as an example. It
still misses both primary workloads. No individual cause, general K
ceiling, or portable speed guarantee follows. The experiment does
not separate the cost of every internal phase. The next useful test
is a small checked helper that preserves lane facts across the two
passes without duplicating the entire loop.

[observed] The [role control](roles.lsrk) rejects interchanged nominal
arguments but accepts mislabeling at construction. The result changed
from 1 to the maximum unsigned word. K rejected storing slice views
in these records. Both the new restart enumeration and existing
targeted tests detected the duplicate and superseded mutants
([negative runs](negatives.txt)). The transfer fixture is an executable
model only. No production bug or additional detection rate is claimed.

[observed] In response to Fable I changed a definition while retaining
its old compiled import. [Direct import succeeded](replay.txt) with
the old semantics. The test's source/object/toolchain fingerprint
rejected that pair. Rebuilding the dependency made the same client
fail. This control does not authenticate a dependency closure or
prevent concurrent edits. Neon would hold precompilation. Astra and
Fable see value in the control. [inferred] Keep the experiment only.
Hold any build integration until paired end-to-end savings and safe
invalidation are demonstrated. These costs concern the exact path.

[observed] A clean [repeat of the C control link](repeat.txt) passed
the checks and reproduced the same [allocation log](controls-memory.txt).
The scheduled-to-tuned integrated ratios were 1.134 [1.132, 1.139] and
1.132 [1.079, 1.135]. Its wider intervals leave the rejection unchanged.
