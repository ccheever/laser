# Data group audit response

The latest audit checked d1965f5bcc on arm64. This response covers
7e1a822e8f with Laser 3214567e and pinned Rust 1.100.1 on Linux x86-64.
The reviewer confirmed the prior signed-zero fix on arm64. I ran the
new code locally on x86-64. The nine rows retain rung 2.

## G1. Finish integration and verify the adapter

The reviewer stopped in stock-clipboard. The new clean-clone check
uses the current library and the unmodified lead assembler. Its
integration evidence includes both engine builds, worker tests, default
returns and independent binding bypasses. The new page selector brings
the binding count to 73. The check records rung 3 as false and keeps
the stock contract, scene mirror and development failures visible.
See REPORT.md for the counts. I stopped an earlier run at the Cargo
build lock to add the window-page change. The final run started from
a new local clone with the lane variables unset, an explicit Rust tree
and a warmed Cargo target.

I also ran the reviewer's Rust-answer fault separately after check.sh.
In the scratch adapter I restored the Rust BTreeMap and stock publication
body and inserted a witnessed call to ce_publish_module_value whose
answer was ignored. The live_samples_commit case passed once with the
witness and once without it under CE_DATA_SKIP. The skip assertion in
oracle/integrate.py rejected this passing test. With the real adapter,
the same skip caused the required test failure. I restored the scratch
files after the experiment. This separate control is outside the 15
skip runs recorded in evidence.json.

## G2. Bounded publication lookup

subscriptions.lsrk now uses a binary digital search tree. A page
contains 32 leases, the group ID and two child links. The low five
resource bits select a lease directly. Every traversed edge consumes
one of the remaining 59 bits. The host lends the selected page, a
cursor and an unpublished spare. K checks the sequence and asks for
capacity before a session effect. Only an accepted effect can publish
a page or change a link. A reserve may increase Vec capacity.

oracle/sparse.rs compares the actual adapter with the original Rust
body on identical session responses. It checks all entries after
each of 308 edge cases, then exercises a million mixed proposals with
map checkpoints. The 11-entry sparse example uses 1,072 bytes across
two initialized pages. At worst a single scattered resource occupies
a 536-byte page. A chain covering all group bits takes 61 K calls
including settlement. The harness asserts that limit on every proposal.

| Distinct resources | Initialized pages | Peak K calls | Rust first inserts, ms | K first inserts, ms |
| ---: | ---: | ---: | ---: | ---: |
| 1,000 | 32 | 7 | 0.111 | 0.119 |
| 4,000 | 125 | 8 | 0.575 | 0.580 |
| 16,000 | 500 | 10 | 2.569 | 2.733 |

These single samples include counting instrumentation on the K path.
They vary with scheduling. The regression check uses the operation
bound and final state. A mutation wrote the page number to the dummy
root when there were no pages. A nonzero sentinel in test_ce_sparse_resource
now catches that write. All 40 subscription mutations were refused.

## G3. Current compiler and mutation inputs

oracle/pin.py reads K_PIN directly. A probe changed only the environment
pin and invalidated all 15 fingerprints. The current compiler ran fresh
sweeps of authority, delivery, header_batch, header_rows, surface and
visits as requested, plus clock, subscriptions, conditional_map and
paths after edits. The full command uses three K test arms for faults
that escape a native replay. Each fresh sweep uses two jobs and at most
40 faults. Across the ledgers 545 of 550 changes were refused. The five
equivalents have explanations in mutation-survivors.tsv. The normal
check also requires a failing test from one directed change per module.

The ledgers for facts, ibex_carrier, kept, replies and turns retain
their original source, compiler and ledger hashes. Before regenerating
their metadata I compared the complete rendered programs and tests
byte for byte with the previous inputs. This accounts for the new
runner and unused vendor content without repeating unchanged sweeps.

## G4. Clock dependency

vendor/engine/core-plan/clocks/timers.lsrk matches the upstream file
including cp_clocks_boot_error and cp_clocks_direct. The join still
takes only CP_CLOCKS_FIRE_LIMIT, equal to 4,096. The base text copy
matches snapshot 007. The default check verifies the newest base copy.

## O1 to O3. Time and carrier observations

The reported negative-time example failed on all three test arms
before the fix. ce_clock_due and ce_data_seek now return presence
independently of the end time. The adapter can carry Some(-1.0).
oracle/float.rs exercises all 5,832 triples from the 18 reported values
and all 40,824 due, seek, live and armed comparisons. The comparison
uses NaN class and otherwise checks bits, including the two zeros.
The two constant target probes remain. K tests exercise both policies.
The carrier continues to request one slot per delivery. Vec grows its
allocation geometrically and the K driver never assumes a batch bound.

## Additional work on the partial row

The conditional map now edits borrowed rows through shared/loans.lsrk.
The million-operation comparison checks order. A K test checks retired rows.
The new ce_data_page_request handles the early return and chooses
whether a changed sample requires the session or the plan. The
983,040 comparisons in oracle/pages.rs use the pinned Page and the
original window methods. The header test now builds the production
module separately on both targets and runs all three sibling tests.
The remaining typed services and payloads are listed in BLOCKERS.md.

# Earlier response for the preceding audit

The following measurements and workarounds describe the earlier
revision. The G findings and current evidence supersede those numbers.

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
