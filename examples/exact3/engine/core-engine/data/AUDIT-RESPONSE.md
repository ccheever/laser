# Data group audit response

The audit reviewed 03cc742837 with the 335a4d45 compiler on Darwin
arm64. The new evidence uses 3214567e and the pinned Rust 1.100.1
on Linux x86-64. I did not have an arm64 execution host. The nine
coverage rows retain rung 2 here. The data.rs row stays partial.

## F1 and F7. Signed zeros and target evidence

Before editing clock.lsrk I ran the four new ordered-zero cases on the
existing implementation. All four failed on optimized native, sanitized
native and Pilot. The inputs were a due deadline of +0 with now −0,
a seek through +0 with sample −0, an armed end of −0 with sample +0
and a live arrival of −0 with sample and now +0.

The adapter probes max(+0, −0) and min(−0, +0) on fixed runtime inputs.
It supplies two independent tie policies. K chooses the second operand
on this host. With ordered ties K intersects the equal operands' sign
bits for max and takes their union for min. Equal nonzero numbers have
identical bits. The new tests exercise both policies, both operand
orders and equal signs. The native oracle compares 1,000 clock input
triples with Rust, comparing NaNs by class and everything else by bits.
See host, generated.max_ordered and generated.min_ordered in evidence.json.
A separate scratch comparison forced both ordered policies and used
Rust total_cmp to break equal-value ties. All 1,000 triples matched.
An arm64 run is still needed for a direct measurement on that host.

## F2. Clean checkout and the whole engine

The conflicting declarations are a shared record and a private owner.
oracle/join.py makes a scratch copy only when both definitions exist.
It requires the private name to occur once in snapshot/mount.lsrk and
renames that owner to CeSnapshotProjection for the flattened graph.
The lead assembler still processes every group, resolves all imports
and rejects other duplicate definitions. The data and state assembly
uses the original sources. No sibling file changed. NOTES.md records
the upstream request. Evidence records the full graph hash and rename.

I ran the group check in a clean local clone with RUST_TREE set and
the lane variables unset, using the existing Cargo target cache. I
also built both production targets with ./check.sh k-only and a
nonexistent Rust tree. The mandatory full graph runs after Cargo.
The independent test counts are printed and saved before integration.

## F3. Reproducible counts

The check regenerated the 79 sample and 19 carrier rows from the
original Rust files. It compared 261 observed decisions across 19
engine cases. All 92 tests passed on each of native O3, ASan/UBSan,
Pilot and Wasm32. Native and Wasm production builds each reported 300
Lean approvals and 198 residual sites. The isolated header consumer
reported 36 and 30. The vendor check matched text.lsrk to 005, 006 and
007, including the newest. The host callback refusal remains LSR0105.
See REPORT.md for the integrated counts and stock failures.

## F4. Subscription memory and index range

The dense slice required 6,000,002 words (48,000,016 bytes) for 11
published resources including index 3,000,000. A three-word sparse
probe first failed on that implementation. The replacement holds 64
(resource, ticket, sequence) triples per page. K selects the slot or
requests the next loan and updates the slot only after successful
settlement. No resource index is narrowed to u32. The adapter lends
pages one at a time. oracle/sparse.rs compares the actual adapter with
the original Rust source on 308 proposals up to usize::MAX, checking
the entire table and change count after each operation. The same
11-entry input now uses 1,536 bytes of live page data. BLOCKERS.md and
research.md record the original debt, spare capacity and scan cost.

## F5. Ibex ownership

The Rust open_ibex_carrier method forwards to the external JS constructor
unchanged. I removed the constant-handle K request and assertion. K
owns drive_ibex_calls_with_fence, including batch order, fence state and
the 64-round limit. The adapter lends only the unpublished verdict
suffix. A K test exercises batch and cursor values above 2^32 without
allocating a huge batch. The real Ibex case and 19 Rust traces exercise
ordinary calls. The coverage row states the boundary explicitly.

## F6. Guarded byte comparisons

The audit found no wrong result at the three guarded eq_at sites.
The seeded Rust comparison now checks one million haptic names against
the pinned vocabulary and one million revalidation inputs against Rust
resource and key equality. It covers prefixes, case, embedded NUL,
malformed UTF-8 and changes in every key byte. The header, message
and conditional-map comparisons each cover another million inputs.

## Mutations and bypasses

I replayed all eight audit changes in scratch, adapting slot offsets,
extent and the verdict comparison to the new layouts. All eight were
refused by tests. M1 and M8 failed the sample replay, M2 and M3 the
capacity test, M4 and M7 the carrier retries, M5 the first nonempty
drive and M6 the fenced drives. The new sweeps exposed two gaps,
negative infinity at the finite guard and a spurious route in an
unrouted batch. The added cases refuse both edits.

The five refreshed sweeps cover clock, subscriptions, ibex_carrier,
facts and replies. The other ten retain their recorded pins. The
fingerprint covers the rendered subject and tests, compiler pin and
all vendor bytes. In total 579 of 586 faults were refused and seven
equivalents are explained in mutation-survivors.tsv. The normal check
also requires one fresh directed failure per module.

The binding probe discovers installed symbols from the staged sources.
It injects a separate early return before each archive call using the
fixture's expected answer. Each run must lose exactly that witness.
This is a binding check. The separate CE_DATA_SKIP runs exercise actual
Rust tests with deliberately incorrect results.

## Further work on data.rs

K now selects replay endpoints, rejects incomplete live recordings
before geometry sync and checks the unfiltered due head. I also found
a u64 overflow trap at the maximum ticket visit count. K now computes
both counters, including wrap and overflow flags. The adapter observes
the host's overflow setting at each store. The Rust comparison checks
72 combinations with each setting, including the state after all 32
caught panics in the checked build. The unchecked build had none.
Rust still owns the typed session and image operations, host payloads
and API turns listed in coverage.csv and NOTES.md. Aggregate u32 loan
limits in the partial file are recorded in BLOCKERS.md.
