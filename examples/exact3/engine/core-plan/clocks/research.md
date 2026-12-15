# Clock port observations

The first slice ran the original private virtual_frame in isolation.
All 26 bit comparisons passed, including unsigned counts beyond i64.
Changing the order to divide first failed the replay. K has i64_to_f64,
so the upper half converts after a sticky right shift and doubles.
No heap is needed for either implementation. The full harness now
runs that comparison inside exact-core-plan. The unsigned conversion
has no direct builtin at 2f0700f0. cp_clocks_unsigned implements the
reverse saturating conversion for duration models in two signed halves.

The format replay exercised 139 private requests, checking exact text,
reservation bytes and relative deadlines. K uses num's civil date and
English names, base snapshot 004 UTF-8 and base/libm's integral and
remainder functions. These are unmodified copies. English relative
reservation models are constant. The scratch model for duration digits
needs at most 22 bytes, including the saturated u64 seconds case.

K now manages a sorted dense slot directory with generation checks.
The first 15-turn trace verified the retained text and width models,
clearing a tag, losing the format, the default format, a change of time
zone offset, due suppression and two timer shapes. A separate K test
exhausts capacity, retries and drops a generation. Rust provides the
backing memory, core transaction, name table and evaluator. The K
effect dispatcher specifies the order of writes to each external target.

## Evidence and limitations

The final harvest extends the 139 formatting cases with a negative
civil year after offset and a timer at the signed conversion boundary.
It reuses the three contracts from the inline Rust timer tests and records
nine step transitions. The 380 vectors also include all 32 flag
combinations, disabled and enabled slots, normal and rearmed completion,
signed zero, nonfinite keys, deadline ties, frame rounding, retained
reservation bytes and 15 successive live snapshots. The reference
bodies stay unchanged in the scratch workspace. Direct private K probes
exercise exhausted stores, stale generations, ordering, discarded
candidates, retry, malformed input, saturation and failed invoke.

The library build approved 418 of 707 sites. The remaining 289 require
runtime checks. The native import probe constructs all four clock
descriptors using the lead schema. The portable join uses scalar and
slice calls and a local relative-time result. No second declaration of a
shared record is necessary. Verifying the join still does not prove a
particular output, completeness of the dispatch target or termination.

Live storage costs 104 bytes of words plus 320 bytes of output space per
slot and an eight-byte prefix count. An open turn also needs up to 48
bytes of effects per candidate and a second copy of the snapshot.
Shifting dense rows on insertion costs linear work. This can regress
sparse, high-churn turns. The timer adapter projects three words per
candidate for its due scan. Billing and allocation failure of the outer
session, a real all-K settlement and no-std Rust integration have not
been measured. Invalid zero intervals and lost unit precision in a beat
loop return an infinite candidate, which the repeating step refuses.
The Rust loop can fail to progress on these out-of-contract calls.

The live directory stores one code for all unrecognized formats. These
all yield an absent presentation with no scheduled tick. Context keys
compare epoch and offset bits plus the slash-separated locale and zone.
The comparison covers admitted finite host facts. It can distinguish
NaN payloads that Rust formatting would merge. A lost ancestor is
reported by the core as a removal. The 65,536 slot indices are the core's
SLOT_LIMIT. Sizing once used the number of writes as an unconstrained
upper bound. That could reject a turn with repeated writes despite few
live slots. The session now supplies the core liveness bit for each
write. K admits at most a full generation of incoming ids alongside
the old snapshot, and prunes the unvisited dead ancestors afterwards.
A regression test repeats the same property and retired generation
and checks the requested storage even at the largest u64 write count.

## Authoring and checking

The early standalone graph omitted base_floor and base_validate.
The production and test builds now start with the same join, including
the base and num providers. The group manifest lists only our functions
so the lead can link other copies of those providers once. I checked the
vendored files byte for byte against base/snapshot/004/text.lsrk,
base/snapshot/005/libm and num in the integration checkout.

The sample of source faults is reproducible with seed 41. It is not
exhaustive. The driver caps execution at five seconds to catch a changed
loop that never advances. An earlier sample exposed gaps in private
checks of small loans, generations, relative output and failed action
dispatch. The added probes inspect the unpublished state as well as the
visible output. See mutation-survivors.tsv for equivalence arguments.

## Audit after compiler update 3

The shared scan lists seven false alarms in core-plan. The clocks join
has no duplicate declarations, i64 slice, arena export or oversized
local. Its largest byte array in the replay is 640 bytes. The base
vendor has typed f32 locals. The clock code uses f64. Same-length
unequal string keys, contexts and presentation bytes exercise dynamic
eq_at needles on 2f0700f0. Length comparisons guard the calls.
Both absent helpers from the early join are now supplied by base.
The library and replay build without reading Rust.

The prior partial rows left the session driver to select evaluator
calls, save and restore change_key, choose storage sizes, filter stale
nodes and iterate presentation effects. The new K cursors decide those
operations, including failures and completion. Caller-owned bytes remain
a synchronous loan as in WORKAROUNDS 09 and PLAN.md. No stored loan,
second session owner, JSON decoder, serde derive, host clock read or
function pointer is required by these two Rust modules.

The two adapter probes run the same code against the original modules
and a separately instrumented copy of the adapter. The ordinary traces
matched. All 16 injected early returns changed a trace. The real
integration has no skip switch. Cargo identifies the probe executable
from its own artifact messages.

Three independent loops use seed 41. The first compared format names,
context construction, property tags, displayed text and width models.
Of 1,500,000 inputs, 186,628 were malformed UTF-8. These were tested as
refusals at the string boundary. Key equality and transfer matched on
another 1,500,000 cases, including 285,988 malformed inputs. Inputs
include byte values 0 through 255, controls, empty strings, prefixes,
extended names and slash delimiters. There is no recursive grammar.
Another 1,500,000 raw f64 inputs compared four base operations with
libm 0.2.16. Floor, ceil, round and Euclidean remainder each had zero
platform differences. NaNs compare by class.

## Integration results

Five vector harvests reproduced all 380 rows, and all 48 tests in the
main replay passed on the three native arms and Wasm. The separate
schema and loan tests also passed. After copying the frozen schema
beside schema.lsrk I separately ran
`$LASER build schema.lsrk --release --lean --target=wasm32 -o schema.wasm`
and `node $PORT/oracle/wasm.js schema.wasm`. The import probe passed
1/1 with no check sites in the emitted Wasm. It complements the native
import check in the default script. All 17 targeted mutations failed
replay as intended.

The final sample targeted 40 of 624 possible timer changes, 40 of 446
formatting changes and 40 of 1,051 live changes. The driver rejected 118
of 120. It accepted only two equivalent comparisons. One tests the
sign of a number already known to be nonzero. The other assigns the
same capacity at equality. The survivor checker requires exactly the
two entries documented in mutation-survivors.tsv.

The Rust adapter supplied the surrounding session. All 195 unit tests
and 262 other tests passed. The sole failure was the app census. Both
stock and adapter found 83 apps against a stored 81, with identical
candidate ledgers. The direct dependent passed 25 with six ignored.
See REPORT.md for the exact failure. This leaves both files at rung 2.
Replacing just the clock bodies in a scratch build cannot demonstrate
ownership of the entire session, application admission or the evaluator.

## Baseline

[Raw samples](baseline.txt) use one warm-up and nine alternating pairs
of 500,000 virtual frames. Each input passes through black_box, and the
Rust harness checks the sums of f64 result bits. Rust and K both ran
optimized. Rust can inline the operation, while K pays a generated
ABI call on each iteration. At 2f0700f0 the median elapsed time was
2.02 ms for Rust and 3.80 ms for K. K was slower in seven pairs. The process peaked at
1,536 KiB RSS for both paths together. Neither scalar kernel uses the
heap. The shared host was busy and this run offers no noise control,
per-arm RSS or integrated timing. It gives no evidence for replacement.
