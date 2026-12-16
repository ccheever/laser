# Account door audit response

## Round 3

The reviewer checked `aa4e82d684` on Linux x86-64 with compiler
`3214567e`. The verdict was **verified with gaps**. The review
confirmed account, fence, headers and product, including refusals.
It found no wrong Rust comparison and no surviving K fault. Its
47 edge cases, million header lists, twelve new faults and the N8
retest are independent results. The local clean run below used
`56e80d131b`. [Coverage](coverage.csv) stays at four complete files,
five partial, one adapter, seven replayed and one untouched.

### F1 — Does the adapter publish the K result?

The old error injection proved that the binding was reached. A1
kept the calls and unwraps, then recomputed eligibility and publication
in Rust. I reproduced this in a disposable overlay. The ordinary
eligible lease passed. Both early errors produced exit 101, so the old
controls gave A1 credit.

[The binding installer](oracle/adapter/perturb.py) now changes one
answer **after** K has succeeded. The [runner](oracle/skip.py) requires
the change marker and a failed observation in the same execution.
The original error marker is forbidden in this pass. The additional
`contract::eligible_hold_publishes_the_callback_value` test first runs
against Rust and against the linked adapter. The lease must receive
revision 17, run the closure once and publish `Some(42)`.

| Changed answer | Required failure in that named test | A1 replay |
|---|---|---|
| `ad_visit_hold` suppresses the eligible visit | `callback count` | The test exited 0 despite the change. The runner rejected A1. |
| `ad_finish_hold` denies publication | `published callback value` | The test exited 0 despite the change. The runner rejected A1. |

The same test checks the stamp, initial eligibility and lease revision.
The [evidence](evidence.json) names a witness for every export. The
clean run refused 93 skips and 93 changed answers. For the latter,
34 used named tests and 59 used the linked vector program, which must
panic or differ from its verified output. Five private observations
use copied helper bodies because later operations can mask timing,
path or state changes. The original suites and their support are
unchanged. One observed change per export establishes sensitivity on
that path. Other branches still depend on vectors, mutation tests
and review.

### G1 — Run time

The reviewer stopped the default run under load and completed the
other correctness stages separately. Here `./check.sh` ran end to end
from an archive and left all 99 input files unchanged. All 326 tests
passed on each of native O3, native ASan/UBSan, Pilot and wasm32.
[Fixed faults](oracle/fixed.py) now stop on the first named wasm32
failure in relevant replay tests. All 61 had such a witness. A build
error or timeout earns no credit. A successful fast run falls through
to the full three-arm check. The separate ledger and benchmark modes
also passed.

### G2 — Platform counts

The macOS dependent run passed 43 and ignored three. Linux passed
40 with none ignored on the audited revision. The upstream host
tests are macOS-only. Both runs traced 32 named dependent tests into
K. The check uses names available on the running platform. The
revised code has only been rerun locally on macOS arm64 and wasm32.

### G3 — Compiler and sample provenance

I added boundary tests for label capacity and invalid states, wide
validation offsets and forbidden bytes, and sampled account and
headers again on `3214567e`. Door changed too. The fast replay refused
39/40, 38/40 and 40/40 respectively. The remaining three also passed
the full replay. [Reasons](mutation-survivors.tsv) cover the redundant
length test, the assignment at equal capacity and the redundant
seal-exhaustion check. No sample timed out.

[The ledger](mutation-results.tsv) retains seven unchanged samples
with their actual pins. The new digest covers the current compiler,
all joined K, vendor files, replay scripts, tests and vectors. Its
first value for a historical row was computed on migration. It cannot
reconstruct the historical environment. Only the three new samples
have a contemporaneous digest. The final clean run verified all ten
rows without repeating a sweep. A separate Rust-free build reproduced
the K and interface files. All three base files match snapshot 007.

### Continuing the partial door

Production source lookup now uses the K name cursor over paired
windows. The old packet parser remains in the oracle. Snapshot
positions are wide. The [direct tests](oracle/tests/door.lsrk) check
row order, continuation, invalid loans, diagnostic capacity and
crossing 2³². Generated comparisons check the live search on the same
million inputs as the old format. Returning the borrowed engine from
its owning stage still requires Rust, so `door.rs` remains partial.

## Earlier update 7 follow-up (before round 3)

The independent verdict below covers an earlier revision. The new
local claim for `fence.rs` rests on the imported `AdFence` and
`AdHolding` records, the [callback protocol](fence.lsrk), a million
comparisons with Rust’s public `Fence`, and controls that bypass each
K entry in the linked run. Generation, revision, epoch, callback
eligibility, result clearing and publication all live in K. The live
atomic and storage lease belong to the caller. The host lends those
objects and executes requested operations, including the commit
inside the lease. Five source files remain partial and `lib.rs`
reexports Rust types.

The [ledger](mutation-results.tsv) pins each sample separately. The
six edited implementations were resampled. The other four keep
their earlier results and compiler pin. The default check verifies
the ledger against source and replay inputs. A retained row in the
[run record](evidence.json) is not a new mutation run.

## Round 2

The reviewer checked `0b618a2e6` with compiler update 4, confirmed
the fixes for F1–F5 and reported no new wrong answer. The verdict was
**verified with gaps**. The following changes and ownership assessments
postdate that review. The [coverage table](coverage.csv) keeps the
highest local evidence at rung 3.

### G1 — Sanitizer startup

On the reviewer's macOS 27.0.1 host the sanitizer runtime deadlocked
during initialization, including on an unrelated five-line probe.
There is no change to the runner or to the required arms. The default
check on macOS 27.2.1 ran all three arms, including ASan/UBSan, and
rejected the fixed mutations. The review host remains unverified.
The compiler and host are recorded in [evidence.json](evidence.json).

### G2 — Two bytes left in the kept path buffer

N8 changed `dst.len-n<3` to `dst.len-n<2`. The real caller always
lends enough space. The direct ABI test `test_ad_kept_path_spare`
in [the portable suite](oracle/private.lsrk) starts from an 81-byte
Origin path. An 83-byte loan must return zero and preserve the suffix
and tail sentinel. An 84-byte loan must publish the exact `kept.exkp`
suffix and length. N8 is now a [fixed mutation](oracle/faults.tsv).
It failed the three-arm replay in the first update 5 run at `40a851e30`.

### G3 — Real handle expansion

[The generator](oracle/generate.rs) runs the reference and linked
implementations separately on 2,147,483,648 and 4,294,967,296 input
bytes. It verifies one grant followed by one read of x, the header
name, the replacement and every remaining byte. The two results have
2,147,483,649 and 4,294,967,297 bytes. Both cases run in `generate`
and the default check. The 4 GiB literal is also projected as an
account subject, once visible and once hidden. These comparisons
require a 64-bit machine with room for both input and output.

### Update 5 ownership after the audit

Three rows now have K implementations for all decisions and logical
state. The host performs typed operations requested by K.

| Source | Change | Direct checks |
|---|---|---|
| account.rs | `ad_project` selects each typed field, hides the subject when required and emits the first error. The native path no longer packs a record. | Field order, invalid continuations, exact diagnostic fragments, 4 GiB subject, one million snapshots and one million outcomes |
| headers.rs | `ad_expand` tracks wide absolute offsets, requests growth and callbacks and controls publication. Diagnostics borrow named fragments. | Window edges, split seals and answers, wide cursors, malformed completions, both real expansions and one million lists |
| product.rs | `ad_launch` binds the directory route once. `ad_opener` captures session, epoch, raw viewport bits and row-pair support and orders the host calls. | Successful and failed native launches, supplied directories, changed completions, fresh factories, distinct viewport words and terminal calls |

Six files still share ownership with Rust. `door.rs` retains typed
stages and queues, `refresh.rs` retains workers and parked payloads,
`shared.rs` retains locked pending completions and `fence.rs` retains
shared atomic liveness and lease callbacks. `sign_in.rs` retains typed
attempts and URLs. `work.rs` retains request and reader lifetimes.
The five assertions in `tests/links.rs` inspect Cargo manifests only.
They pass unchanged and remain at rung 0.

### Update 5 verification

The full `./check.sh` passed on an archive of `98ddf7a0f` using
compiler `91ed8193`, Rust 1.100.1 and Exact3 `fa6a2bcc`. All 49,068
regular files retained their paths, contents, sizes and modification
times. A separate build with fresh caches and both Rust tree variables
unset produced identical joined K. All 13 vendored K files matched
the integrated tree and the three base files matched snapshot 006.

- Lean approved 558 sites and retained 169 runtime checks. All 312
  tests passed separately on native O3, native ASan/UBSan, Pilot and
  wasm32. The three-arm replay rejected all 52 fixed mutations.
- The linked example matched all 257 stock rows. Ten million generated
  comparisons, nine packet and window cases, the wide cases above and
  36 counter comparisons across four profiles passed.
- The unchanged door suite passed 65 cases with 60 named K traces.
  Apple account origin passed 43 with 32 named K traces and three
  ignored Swift checks. All 90 exports ran. Skipping each one separately
  failed a previously passing case with `Fail(987654)`.
- The default sample rejected 394 of 400 changes across ten modules,
  with no timeouts. The six survivors matched the reviewed
  [equivalence table](mutation-survivors.tsv). The [study](research.md)
  includes separate spot checks, scope limits and the benchmark.

## Round 1 history

The first audit of `3b5476346` refuted the earlier completeness claim.
The first response lowered all nine implementation rows to partial.
The following sections describe that revision.

### F1 — A literal header at the 32-bit boundary

The [regression vector](oracle/wide-header.tsv) specifies header A, a
value of 4,294,967,296 copies of v, seal S, a grant returning true and a
read returning no value. Before the fix the comparison printed

```
Rust returned Ok with 4294967296 bytes
K wide header: "header exceeds portable slice size"
```

The adapter now lends up to 1 MiB at a time to `ad_literal` in
[headers.lsrk](headers.lsrk). If K finds no delimiter across the windows,
the original value goes through unchanged without allocating a draft.
A one-byte delimiter cannot straddle two windows. A hit sends the entire
value through the existing handle parser, preserving callback order.

The default check and `./check.sh generate` run the stock Rust function
first and pass the returned string to the adapter. The check verifies
the length, every byte, the header name and absence of callbacks.
The same comparison places a handle immediately before, at and after
a window boundary. A fixed mutation changes the delimiter byte.

At that revision there were still size limitations. Header lists, handle-bearing values,
expanded drafts and errors can exceed u32 capacity. Packed field names,
input strings and output records in account projection can also exceed it.
Both rows are partial. The large test needs a 64-bit host and at least
4 GiB for one string, in addition to the running tools.

### F2 — Ownership and status

| Partial file | What Rust still provides |
|---|---|
| headers.rs | String storage, window loans and provider callbacks |
| door.rs | Stage payloads, engine and queues, clock, file operations and the non-Unix path |
| refresh.rs | Worker and parked payloads, atomics and Instant comparisons |
| sign_in.rs | Typed attempt, callbacks, controller, URL and clock |
| shared.rs | Mutexes, typed pending queue and backend operations |
| work.rs | Work payloads, readers and carrier callbacks |
| fence.rs | Arc, atomic liveness, lease callbacks and store forwarding |
| product.rs | Platform, draw closures, viewport and engine construction |
| account.rs | Packing plan names and reconstructing Value, with the limit in F1 |

The reviewer confirmed account.rs at ordinary sizes. Its inferred limit
is why this response also lowers that row. The adapter now passes the
raw phase word to `ad_awaiting`. K rejects an idle or invalid phase
before matching tickets. The phase tests cover all four tags 0 through
3 in both callback modes, including otherwise identical zero tickets.
The original door and dependent suites run through the overlay.
The integration check requires named runtime tests to enter K and
injects an early return at every exported door function, including the
new literal scanner. Each injection must fail with its specific marker.

### F3 — Length prefixes and error room

The private replay uses a nonzero fourth byte with low bytes that would
otherwise describe a valid name. Truncation must fail for account fields,
grants and source lookup. Each matching packet with the high byte cleared
must succeed. The [fixed mutations](oracle/faults.tsv) shorten all three
loops, including M4a and M12 from the audit. The generator also passes
complete names of 16,777,215 and 16,777,216 bytes to each reader. The
account error is compared with stock Rust. For source and grant lookup
the input is a single exact match with a known row and reader.

M11 previously failed only in the generator. A new private test checks
the exact refusal buffer threshold and one byte below it, including
preservation of untouched output on a growth request. The fixed suite
now mutates the 128-byte allowance to 12.

### F4 — The default run now includes kmutate

The default `./check.sh` calls the same [sampler](oracle/audit.py) as
`./check.sh mutate`. Each private copy joins its own K and replays the
committed vectors plus private tests on wasm32. The check compares
each file's SHA-256 and counts with [the sample](mutation-results.tsv).
It rejects timeouts, changed survivors and any survivor without an exact
entry and reason in [the review table](mutation-survivors.tsv).
The run writes fresh per-file reports below the build output and records
commands and counts in [the evidence](evidence.json).

### F5 — Overflow and release behavior

K refuses a checked increment before mutating state. The adapter
translates that refusal with the same Rust addition as the original.
If overflow checks are disabled, the operation returns and K resumes
with wrapping enabled. Zero is then a valid issued ticket. A busy
sign-in retains the old attempt while advancing the sequence. The Rust
reference counts visits only under debug assertions, so K consumes the
slot without counting it when debug assertions are off.

The [profile comparison](oracle/counters.rs) links the same K archive
and includes the installed adapter helpers. It compares the counters
against Rust addition at zero, one below u64 maximum and the maximum.
It checks exact panic text and unchanged state on refusal, and validates
the published state on success. The default check compiles all four
combinations of debug assertions and overflow checks. This isolates the
counter transitions without running 2^64 live requests.

### Verification of the first revision

A full run from archived commit `10a31438a` on macOS arm64 left all
41,598 regular files unchanged. A second build with empty caches and
both Rust tree variables unset produced the same joined K digest.
All three vendored base files matched snapshot 006. The run used
compiler `9d7587d8` and Rust 1.100.1.

- All 301 tests passed on native O3, native ASan/UBSan, Pilot and wasm32.
  The three-arm check rejected all 39 fixed faults.
- The comparison matched all 255 stock rows and ten million generated
  cases. The wide-header vector, nine packet and window checks and 36
  counter comparisons also passed.
- The door passed 65 tests. All 60 runtime tests entered K. The dependent
  passed 43 tests and ignored three Swift checks. Every one of the 90
  injected early returns failed its control.
- The sample rejected 395 of 400 mutations with no timeouts. The other
  five matched the reviewed equivalence table. Separate changes to a
  sample report simulating a timeout, a new survivor and a missing
  survivor were all rejected.

The first independent run covered Linux x86-64. Both the second review
and the subsequent local runs used macOS arm64. A revised Linux run
remains outstanding.
