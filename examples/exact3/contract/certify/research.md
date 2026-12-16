# Contract certification findings

The named primary workload is 1,000 fresh certifications of bounded
multiplication from soundness_regressions.rs. Check every answer against
the full first result and compare that result between binaries. Seven
alternating pairs time the release entry including projection and output
conversion. Peak RSS includes setup and the process image.

K joins snapshot 002 (digest, number, text), contract-certify-validator,
contract-analyze and the syntax helpers. The dependency refresh in b0efb530a
included the analyze walk. I replaced the local footprint implementation
with ca_read_set for scoped reads, ca_action for transitive effects,
ca_chain for witnesses and ca_check_only_writes for the frame verdict.
frame.lsrk projects an internal frame request from those K results.
The source and expanded syntax projections remain distinct. The former
carries derives and lexical bindings. The latter carries calls, tasks,
sequences and mutation callbacks. store.lsrk owns local allocation,
strings and persistent lists.
Wide operations reuse the validator's two limbs and add unsigned division,
gcd and multiplication. The checker uses explicit stacks for recursive
expressions, execution blocks, caller search and footprint traversal.

The first nonlinear diagnostic mutation survived. It changed only the
defensive second guard in arithmetic. The recursive syntax gate had
already refused both variable operands with the original diagnostic.
I moved the diagnostic to cc_nonlinear and used it at both sites. The
mutation still changes the same literal. The public x * x case now
exercises it. The defensive branch cannot independently be reached by
this syntax. See the seed log for the first vector that detects it.

## Ownership and boundaries

The typed syntax boundary supplies Debug spellings used as key material,
view attributes and scoped child edges. The dependency snapshot has no
complete component Debug printer. K validates UTF-8 and owns the hash,
the key comparisons and ordered append log. The Rust adapter converts
published certificate JSON to upstream values. K emits the JSON and
calls the vendored K validator before committing. The independent bogus
certificate fixture is also replayed directly through that checker.
The syntax lexer in analyze's dependency snapshot used an earlier
spelling of a parameter in the number helper. Using the source syntax
lexer unchanged resolves that mismatch. The vendored base text is used
for UTF-8 validation. No case-conversion tables are queried.

The plain-record import does not cover the validator's boolean and
nested records and record-valued functions. A fixed source order and
tab expansion allow a single join. A u32 subtraction guard for cache
append hit a Lean cutpoint failure. A widened byte count and early returns
worked. Residual guards still run at execution time.

An extra native probe with very short word loans found a trap and a
stall in the first version. Several failed allocations could alias the
same placeholder. The allocator now latches failure and each allocation
or clone is checked before use. After the change, sweeping the first
1,600 working capacities on each of 100 inputs found no wrong result or
trap. Ten sizes per vector remain in the runner, including a check that
refusals leave the published cache length at zero.

## Evidence and limits

The fixtures cover every original regression, cache hits for both
verdicts, strict inequality boundaries, symbolic equality, split goals,
capture parameters, frame failures and branch costs. The raw solver
oracle uses the original private Rust module in the harvest example.
It compares optional signed bounds, remaining credit and every ordered
u128 witness, including repeated terms, a checked product overflow,
wide division and both sides of the 128-row frontier. The 14 raw solver
cases and one independent dependency case use the K entry directly. Additional
vectors exercise shadowed reads, persistence, queued mutation replies,
clock and missing actions, both match statements, symbolic branches
and the entire unsupported function list.

Untrusted word graphs and offsets beyond the portable u32 limit are
outside the interface. The randomized cases sample small components.
Long call graphs, queue and clock interactions, host allocation failure
and Rust overflow panics on arbitrary private solver inputs have weaker
coverage. The maximum portable counter for visits is u32. The step
limit is u64.

## Compiler and mutation audit

Laser 2f0700f0 verified 2,212 of 4,620 sites on each target, leaving
2,408 residual checks. This is 24 more approvals per target than on
378c10b8. The join has 653 distinct declarations and no
duplicate top-level names. Neither library uses eq_at, arena_new or
Slice[i64]. The base number helper converts each f32 operand into a
local before arithmetic. No f32 literal enters arithmetic directly.
The largest fixed array in this library occupies 640 bytes. Larger
workspace arrays occur only in the native test generator.

The original nonlinear literal and equality split mutations remain
in the release gate. It took more than identity examples to detect a
reversed equality branch. The corpus now compares x equal to 1 and
negative 1 at boot with x initially zero, and equality over separate
columns. The private tests cover unbound domains, cancellation with
an unsafe operand, exact parser capacity and negative intervals.

kmutate sampled 391 faults in all ten local implementation files.
The original runs refused 337, with zero timeouts. For the other 54,
we replayed retained binaries with the expanded Rust corpus and rebuilt
copies with private K tests where needed. Eighteen more changes failed
on a Rust vector, 31 failed a K test and five were equivalent. The
original samples and rechecks (oracle/kmutate/recheck.tsv at 26ccaa895) span the
compiler update. They are separate from the release mutations recorded
against a single compiler in [evidence.json](evidence.json).

A test of subtraction with a large operand accepted a changed guard.
Its first wide integer overlapped the second operand's header, and
the work cursor also allowed an allocation inside the operands. The
test now verifies that it has exactly 2^53 and 1 in disjoint storage
before exercising the guard. The changed program fails that test.

## Differential and integration results

The single-pin gate matched 174 Rust vectors in Wasm and native code.
All 209 tests passed under optimized native code, ASan/UBSan and Pilot.
The 35 K tests include the private arithmetic and allocation checks.
The release replay refused all 25 explicit mutations and checked 1,740
short workspaces. The Rust adapter passed all three original tests and
all 159 public transcripts. The remaining 15 vectors use the private
solver and the standalone dependency entry.

The only direct dependent, exact-session-verify, reported 114 passed,
6 failed and 16 ignored through K. The stock control gave the same
counts, failing tests and panic messages after removing process IDs
and the optional Rust backtrace hint. Both runs keep the full suite.
The gate exits nonzero and the four coverage rows remain at rung 2.

## Release baseline

For 1,000 bounded multiplication calls, the median total in the seven
alternating pairs was 63.942 ms for Rust and 246.347 ms for K. K took
longer in all seven pairs. The median paired difference was +192.900 ms
with an observed range from +45.583 to +218.482 ms. Both arms had a
median process peak RSS of 3,840 KiB including setup. The raw samples
are in [bench.csv](oracle/bench.csv).

Running the Rust binary twice per pair gave a median absolute gap of
3.940 ms and a maximum gap of 66.126 ms in [noise.csv](oracle/noise.csv).
This is a slowdown on the measured workload. The timing includes
projection, fresh storage, proof work, certificate conversion and answer
checks. These samples do not isolate the cost of each step. The small
input exercises neither large elimination frontiers nor cache reuse.

## Second audit response on Laser 9d7587d8, 91ed8193 and 335a4d45

[observed] The audit of f871cbfb9 found one wrong answer class (a later
row's overflow hid an early Farkas witness, 1,485 of 100,000 generated
systems), two mutations no check refused, stale vendored base, a check
that passed with K skipped, and Rust doing work a row claimed for K
(serde_json building the Certificate, Debug text for the cache key).
AUDIT-RESPONSE.md maps each finding to its change and check.

What moved into K: the Certificate now leaves K as words in field order,
written after the K checker accepts the JSON form, and the adapter only
assembles fields. The session cache gained a hash index kept at the end
of the caller's buffer and rebuilt in one pass when the buffer grows; a
full cache has its own answer, so the adapter grows only the cache.
Op 2 now decodes as serde does, and a rejected document is a result.

What Rust still owns: the Debug text of Component and PropertyDecl. K
hashes it, but formatting the derived Debug of the whole syntax tree in K
would mean porting Debug for every syntax type; lib.rs stays partial.

The generated differential (oracle/fuzz.rs, in the check) found two
classes the vectors had missed, both in the private solver at i128
extremes [observed]: Rust's debug build panics on negating an i128::MIN
pivot, and the solver's budget runs out on a later row before any pivot
is sorted, which K did not model because it dropped rows past the budget
before solving. Making panics results needed Rust's evaluation order in
four places; see BLOCKERS.md. After the fixes, 1,000,000 inputs per entry
(properties through one session, requires_discharged, certificate JSON,
linear systems) showed no difference. Of the properties 4.8% are
certified; most generated invariants are not provable, which still
exercises the solver to its "could not certify" end.

Costs [inferred, not measured on this pin]: publishing a certificate now
writes it twice (JSON for the K checker, then words), linear in its size;
a cache lookup hashes 131 words and walks one chain instead of scanning
every record. The release baseline below predates these changes and was
not rerun.

Compiler 91ed8193 replaced 9d7587d8 at 18:17 CET on 2026-12-15, during
a full check. Verify runs that overlapped the rollout rejected the
vendored base_scale10 and every caller (fail-closed); the same join
verified unchanged a few minutes later, twice, with no cutpoint failure.
The whole check was then rerun on 91ed8193.
Lean certified 2,906 of 5,765 sites on each target; the rest stay dynamic
checks.

Compiler 335a4d45 (update 6) replaced 91ed8193 at 20:45 CET, during the
first kmutate pass, so that pass was repeated: origin/port/exact3 was
merged, both checks and both kmutate samples ran again on 335a4d45, and
evidence.json and oracle/kmutate hold those runs. The mutation results
were the same fault for fault. Lean still certifies 2,906 of 5,765
sites.

Mutation pass on 91ed8193 and 335a4d45 [observed]. The earlier kmutate
driver compared only the committed vectors and a few workspace sizes, so
a mutant that answered correctly at 16,384 words but used more space, or
that differed only on inputs the vectors lack, survived silently. The
driver now requires every answer at each vector's smallest workspace per
buffer (oracle/workspace.txt, regenerated and compared by the gate), and
runs the generated differential (1,000 inputs per entry) against each
mutant that passes the vectors. Seed 1, at most 40 faults per file: 391
faults, 374 refused, 17 survivors, each argued equivalent in mutation-
survivors.tsv. Closing the others needed 200 seeded linear systems, two
u128-weight systems and a two-state case as vectors (vectors.txt grew
from 211 to 414 lines, the first 211 unchanged), and private tests for
cache rehash space and gcd normalization of u128 weights. Two forms.lsrk
survivors looked like a missing overflow test; a Rust probe showed the
overflowing product unreachable, because cc_supported refuses a product
of two non-constant factors before evaluation, as Rust's syntactic check
does, so they are recorded as equivalent rather than tested.

## Third audit response on Laser 3214567e

[observed] The audit of 549c1a092f rated certify VERIFIED WITH GAPS. Its
one finding, G1, was that four vendored analyze files no longer equal
their owner, so the check stopped at stage 1. Re-vendoring them brought
in the owner's new framing. In analyze's framed text a NUL in a name is
byte 254 and an empty chain member is the lone byte 253. analyze's
adapter decodes both in Rust.

certify is the one consumer that hands analyze's output back to analyze
inside K. It turns each footprint chain into rows of its own frame
document, then reads the only-writes answer. So the marks reached
certify's answers. An action named `""` gave `via go -> \xfd -> write y`
where Rust gives `via go ->  -> write y`, and NUL gave `\xfe`. The
adapter's from_utf8 panicked on both. No parsed program can name an
action `""` or `a\0`, but the public API takes a Component, so a caller
can.

Vectors 414 to 431 build those names into the AST in every place the
footprint walk reads them: callee, caller and After target, written
slot, allowed slot, and the action of a send cycle. The fix is
cc_unframe: decode 253 alone as empty and 254 as NUL wherever certify
crosses that boundary. The bytes cannot occur in UTF-8, so the decoding
is exact.

What this says about vendoring [inferred]: the stage-1 check proves a
copy is current, not that the consumer still speaks the owner's
internal format. An owner's private encoding is part of what its
consumers import whenever they compose its K outputs without going
through its adapter.

The re-vendored code is about 730 more joined lines, mostly analyze's
key and value formatting that certify does not reach. Lean now
certifies 3,106 of 6,344 sites on each target. The cost of the larger
join was not measured. The release timings above predate it.
