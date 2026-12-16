# Collection host audit response

## Third review of aa4e82d684

The review confirmed all twelve rows. It found three accepted K
mutations and a call-and-discard bypass. It reported no incorrect
answer from the unmodified implementation.

### F1. Closing with a packet and ending a source

oracle/trace.rs includes the original queue.rs with its wasm32
configuration enabled for a native test. Opcode 21 in traces.json
carries control 0 for settle, 1 for close and 2 for end_source. The
25 traces now contain 57 settles, three closes and two source ends.
The existing replay decoders already forward the control argument.
The paired traces at the end use ticket 40, reply 680, packet size 64
and packet debt 1. The open queue asks for the packet debt and holds
the answer. After close, Rust returns Reply(40, 680) immediately,
without querying that debt. The next step is Idle even with debt 1.
After end_source the barrier survives and the read and write are gone.

oracle/queue.py explicitly removes each closing guard in turn. N10
changes the command sequence at the answer and N5 issues maintenance.
The native owner and packed Wasm replays also consume both traces.
The packed replay checks exact copy length against an oversized
destination and checks the read counter when no reply or retry waits.

### F2. Commit precedence and short reads

oracle/source-guards.lsrk checks both the normalized completion and
the refusal-tag path. Oversize wins over Busy, while an accepted
commit leaves Busy in force. HostFailure with an accepted commit
sets the uncertain action, while an ordinary answer is priced.
The existing uncertain arm sets the flag and omits the packet.
These are protocol table tests. They make no assumption that a
particular engine emits both conditions in a single call. N3 and
N4 are explicit swaps in the messages suite.

The same suite seeds N9. For public read 4, three ID bytes must give
33 and four must give 34. Existing trailing-byte, retry, settling
and price tests cover N1, N2, N6, N7 and N8. The earlier checked
arithmetic and reason regressions R1 and R2 remain.

### F3. Results visible to the caller

oracle/generated.py still requires successful calls on 24 paths.
It also instruments successful K returns in scratch bindings.
oracle/calls.rs starts each probe from a fresh fixture, checks the
unaltered result against the reference, perturbs one K result or
state transition and requires a changed caller observation. Examples
include the actual first byte of a resume frame, the next queue step,
ticket cancellation after ending a grant and the committed size.
A trap cannot pass this positive run.

The scratch adapter in oracle/bypass.py can restore the stock answer
or state after doing the K work. Each of the 26 probes runs this
control separately. The check requires the specific discarded-output
assertion for each probe. B1 is a separate edit inside read itself.
It calls frame on the resume, discards it and returns Rust encode.
The changed first byte no longer reaches the caller, which makes the
source.read assertion fail. The earlier 21 early returns and ten
defective K decoder results are checked separately.

### G3. Standard catalog

The static descriptor identifies the Rust Engine and selects the
standard case. In that case catalog calls ch_schema at run time.
The adapter passes those words to ch_batch_schema and ch_record_schema.
Only explicit caller descriptors are marshalled field by field.
The trace requires ch_schema for resume, begin_page, apply and
frame. Two extra probes change the returned catalog count and require
different apply and frame answers.

### Cross-cutting checks

Growth of adapter scratch and output loans saturates at u32::MAX.
Two arithmetic tests cover growth from 2^31 and the initial margin
near the limit. Wire field lengths are u32. The single-slice ABI
does not represent a larger aggregate frame. Pricing now selects
wrapping or checked addition explicitly. The harness compiles the
Rust fold and K adapter with all four independent combinations of
overflow checks and debug assertions and compares all 29 results,
including caught panics. The base check compares bytes against the
newest published snapshot. The vendor copy matches 005, 006 and 007.

The new sample on 3214567e covers the three changed units. Of 120
faults, 113 failed on the first pass. Five more failed when replayed
against the new vectors. The two equivalent changes are explained in
mutation-survivors.tsv. The normal check verifies the recorded inputs.
Prior samples keep their own compiler and source revision.

### Clean verification

The check at 76e6ec18da ran from a fresh archive with empty Cargo
and compiler caches. All 77 three-build checks passed, 118 targeted
faults were refused and all 18 million comparisons matched. The
ten named K faults failed as expected. evidence.json records 255
main commands and 46 named-fault commands. Coverage remains nine
files on rung 2 and three on rung 1. The web-host Session provider
and an actual Rust dependent remain unavailable.

## Second review of 95a46ed5c

The reviewer confirmed all 12 coverage rows and observed no answer
difference. The verdict was VERIFIED WITH GAPS. The following
changes address the three gaps.

### 1. Rust delegation

The ordinary check now requires ten particular wrong answers after
linking against faulty K. The five additional calls cover apply,
coverage, begin_page, cancel_page and take. The stock and unmodified
adapted calls must agree first.

A second test build instruments temporary copies of the generated
bindings after the K call succeeds. oracle/calls.rs resets the trace
for each invocation and requires the expected entry points on 23
paths. The check requires a trace for every method in the existing
21 early-return tests. It includes a real open followed by take on a
live lease, both ordinary and repeated apply, a batch over the cap,
page commands, grant teardown and queue creation, push, settle and
step. The borrowed engine accessor simply returns a reference.

I reproduced the five stock substitutions in scratch copies.

| Seed | Substitution | First failed requirement |
|---|---|---|
| F1 | Source::read | ch_read |
| F2 | apply_with_schema | ch_batch_schema |
| F3 | coverage, begin_page and cancel_page | ch_source on coverage |
| F4 | ViewPort::take, using the lease word and Rust packet encoding | ch_take |
| F5 | coverage | ch_source |

All five traces were empty on the substituted call. The control
observed successful calls on all 23 paths. Because F3 stops on
coverage, I also replaced begin_page and cancel_page separately.
Both failed at the missing ch_source call for the replaced method.

### 2. Queue service conditions

The Rust trace harness now queues a Busy write and nine reads,
serves eight, then pays for the retry. Four streams report debt
0, 1, 2 and u32::MAX after maintenance. Debt 1 renews the read
allowance. Otherwise the paid retry goes first. These traces run
on the three native arms and the packed Wasm queue. A5 removes the
paid guard and A7 resets the run for any nonzero debt. Both are
ordinary queue mutations in oracle/queue.py.

### 3. Source and view boundaries

| Edit | Check |
|---|---|
| A1 | Three Rust receipt frames use 2^56 minus one, 2^56 and u64::MAX. K must preserve the frame and install the full lease. |
| A2 | With a live lease and a matching request, cancellation ignores id zero and closes id one. |
| A13 | Lookup fields are tested one byte short, exactly complete and with one trailing byte. |
| A14 | With 15 bytes an open cannot read the lease. At 16 and 17 the decoded lease is installed before the incomplete body fails. The test checks both words and status. |
| A12 | A row at position 3 fails with an upper cut Before(3) and succeeds with After(3). Position 4 fails with After(3). The comparator equality edit is equivalent as explained below. |

ca_position_bytes appends a side byte. ca_position_key uses 1.
ca_cut_key uses 0 or 2, including one-byte sentinels. ca_cmp checks
all bytes and length, so a row can never equal an upper cut. The
check reverses the upper comparison to test the reachable branches.
The equality edit has a separate line in mutation-survivors.tsv.

The stale collection files were replaced from 74a884c05. All 153
vendored K files match their upstream copies. The base text file
matches both 005 and the current 006. The check disables Cargo LTO
for portable linking of the adapter test executables.

### Independent edit replay and survey

I repeated A1 through A14 in disposable copies with the current
compiler. All 13 behavior-changing faults failed their units. A12
was the sole equivalent edit. The separate kmutate survey exercised
all 23 implementation files, with seed 1 and at most six edits per
file. Of 117 sampled edits, 111 failed. The six remaining edits are
documented in mutation-survivors.tsv, including the sticky failure
returned by ca_alloc after an invalid span. The two sets overlap.

### Remaining worker work

The new combined session code manages provider attachment, release,
buffer initialization and transfer. Eighteen Rust observations cover
consecutive inputs across both roots. Caller-owned storage and the
synchronous browser import and export boundary remain external.
The worker stays partial.

### Clean verification after the second review

At 121c399d4 a clean archive passed ./check.sh in 17 minutes
17 seconds on 9d7587d8 and Rust 1.100.1. All 65 three-build tests
passed, all 108 seeded mutations failed, and K matched 14 million
native inputs and two million Wasm submissions. The check rejected
21 adapter bypasses, detected all ten changed K results and verified
23 paths through the generated bindings. It also rejected ten
named faults with the original Rust diagnostics. The earlier Wasm
test loop proof failure and its resolution are in research.md.

A separate build from that archive with RUST_TREE unset produced
four native libraries and four freestanding Wasm modules. All
implementation joins were byte-identical to the previous standalone
build at 9b4c84852. The test generator changed after that build.

## First review of aa1a78cb3

The independent review of aa1a78cb3 found three behavior differences,
two surviving mutations and a gap in adapter verification. The results
below describe the first repair and its original rerun.

## 1. Source reads

Before the fix, the six source cases in oracle/direct.jsonl returned
the wrong text twice, ran coverage once and panicked three times.
The panic was `assertion left != right failed: left: 0, right: 0` in
the adapter's error lookup. The vector commit was 5df2f9934.

Source::read now calls ch_read. K checks the four-byte ID boundary
before rejecting every opcode except resume and lookup. Coverage,
begin, cancel and apply have their own entry paths. The combined
worker dispatch remains available. The adapter only converts to
external engine types after K has accepted the operation and bytes.

The check regenerates all eight direct reads from the stock modules,
compares the real adapters and exercises the same inputs and exact
error bytes in test_ch_direct_reads. test_ch_caller_catalog tests
IDs of three, four and five bytes. The native generator adds a
million unsupported source calls across all 254 excluded opcodes.

### The private descriptor and buffer limits

A valid one-field unsigned descriptor and Remove reproduced a further
difference in 2f684b4e5. Rust returned an encoded apply answer and the
adapter returned `supply a valid collection batch`. The adapter now
passes all collection, field, projection and source tables from the
typed descriptor. ch_batch_schema and ch_record_schema construct the
catalog in K. The original and adapted private calls run in
descriptor_case. The K tests cover malformed, short and full catalogs.

ch_bare reports 61 for insufficient output and 13 for insufficient
workspace. The adapter grows the corresponding loan. test_ch_bare
includes an empty destination, the last missing byte, the exact row
length and a short workspace. The generated run also sends a 32 KiB key.

The batch path now checks primary-key uniqueness in O(n log n)
comparisons using scratch handles. No vendor file was forked.
test_ch_pages uses twelve Rust vectors and the native test compares
pages up to 4,000 rows. See research.md for measurements.

## 2. View reads

Both direct calls to read with opcode 15 used to return an empty poll.
ch_take now polls a lease separately. ch_view decodes the identity
before returning a request error. The zero-byte and eight-byte cases
are in the same vector commit as the source reads. The K replay uses
a live lease. The native generator cycles through all 250 excluded
opcodes for a million calls and verifies the lease after each one.
test_ch_bad_port checks both loan limits on read and take separately.

## 3. Preparation and Busy

Before the fix, test_ch_busy_preparation returned zero on each of
Pilot, optimized native and sanitized native. ch_finish now disables
preparation transfer in ch_buffer on a Busy apply. The test starts
with Full pending, checks the immediate Busy reply, drives a queue
retry and checks that the next success receives Full exactly once.
The worker fault forces attachment on Busy. test_ch_external_report
also distinguishes the individual payload words of a borrowed error.

## 4. Independent mutations

The price oracle records release arithmetic at the last nonwrapping
sum and the first wrapping sum for both packet and record. It includes
the pair (u64::MAX, 0), which gives packet 11 and record 37. Both
checked-addition mutations now trap in test_ch_price. The reason
test checks exact lengths and bytes for every host string from 49
through 56. Both M1 and M7 are also in the ordinary check.

I repeated the reviewer's ten individual edits in disposable copies.

| Edits | Rejection |
|---|---|
| M1 | test_ch_price reported Overflow |
| M2, M3, M9 | Node packed queue assertions failed |
| M4 | test_ch_messages reported case 8 |
| M5 | test_ch_bad_port failed |
| M6 | test_ch_replies failed |
| M7 | test_ch_reason_limits failed |
| M8 | test_ch_worker failed |
| M10 | test_ch_admit failed |

The separate kmutate survey covers all 22 implementation files with
seed 1 and at most six edits per file. New survivors exposed the
borrowed-error guard, the split view loan check and a caller-catalog
guard. All three are covered on rerun. The per-file totals and
equivalence arguments are in mutation-sample.tsv and
mutation-survivors.tsv. This is a sample of compiler edits.

## 5. Delegation to Rust

The existing 21 early-return tests still run. The new adapter_faults
check first compares five source and view calls with stock Rust,
then links the same adapters against a faulty K library. Resume,
lookup, unsupported source read, opening a view and unsupported view
read must each produce a specific changed diagnostic. A panic or an
unchanged Rust answer fails the check. In a separate scratch copy
using the stock Source::read body and stock view module, ordinary
comparisons passed but this test failed with
`K faults hidden by adapter`. The queue's named K faults remain in
the native replay.

## First clean rerun

The crate and snapshots archived from 251086960 passed in fresh
output directories on compiler 2f0700f0 and Rust 1.100.1. The 57
three-build tests agreed and all 98 hand-seeded edits failed. The
native comparison matched 14 million requests and the worker
comparison matched two million submissions. All 21 early returns
were detected, all five changed K results reached the adapters,
and the ten named faults reproduced their expected diagnostics.
The separate sample rejected 106 of 111 edits. Five equivalent
survivors retain their documented explanations.

## Reproduction and limits

Run `./check.sh` as described in README.md. The ordinary check uses
the published base snapshots in the checkout, resolves Cargo artifacts
from its JSON stream and records the actual command list and counts.
The standalone build with RUST_TREE unset needs only the committed K,
the compiler and the build tools. It emits four libraries and four
Wasm modules. See coverage.csv for each evidence level.

The partial worker still needs the synchronous web-host session,
browser file imports and a complete Wasm engine provider. The native
adapter uses the Rust collection engine and Wire for typed transfers.
The queue and native source tests run unchanged, but no real Rust
dependent exists at this pin. The seed tests compile Rust text, so
the equivalent K edits are separate replays. Rungs 3 and 4 are unclaimed.
