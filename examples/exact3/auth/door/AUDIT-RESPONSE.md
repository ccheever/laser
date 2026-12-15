# Account door audit response

The audit of `3b5476346` refuted the claim of complete source coverage.
The [coverage table](coverage.csv) now records nine partial source files,
one reexport adapter, seven replayed tests or fixtures and one untouched
manifest test. The rung measures which checks ran. A partial file at
rung 3 still has Rust implementation work. No row claims independent
confirmation.

## F1 — A literal header at the 32-bit boundary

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

There are still size limitations. Header lists, handle-bearing values,
expanded drafts and errors can exceed u32 capacity. Packed field names,
input strings and output records in account projection can also exceed it.
Both rows are partial. The large test needs a 64-bit host and at least
4 GiB for one string, in addition to the running tools.

## F2 — Ownership and status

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

## F3 — Length prefixes and error room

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

## F4 — The default run now includes kmutate

The default `./check.sh` calls the same [sampler](oracle/audit.py) as
`./check.sh mutate`. Each private copy joins its own K and replays the
committed vectors plus private tests on wasm32. The check compares
each file's SHA-256 and counts with [the sample](mutation-results.tsv).
It rejects timeouts, changed survivors and any survivor without an exact
entry and reason in [the review table](mutation-survivors.tsv).
The run writes fresh per-file reports below the build output and records
commands and counts in [the evidence](evidence.json).

## F5 — Overflow and release behavior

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

## Verification of the revised port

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

The previous independent run covered Linux x86-64. These revisions
still await a Linux rerun and the coordinator's independent review.
