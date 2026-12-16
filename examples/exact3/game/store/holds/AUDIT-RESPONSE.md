# Holds audit response

The review covered revision `31a620780c`. The [coverage ledger](coverage.csv)
still has three partial source rows and six replayed test rows at rung 3.
No audited result differed from Rust. The changes below close gaps in what
the check can detect. No production K behavior changed.

## G1 — reproduce integration

The independent run stopped during the stock build. I ran the full
`./check.sh` from a clean Git export of the merged store and base snapshots
at `2a517797d2`, reusing the lane's Cargo and Laser caches. This was a
macOS arm64 run. The [evidence](evidence.json) records the compiler and
Rust pins, commands, stock and adapted results, individual cases and
shape verdicts. The generated evidence files belong to the checkout where
the command runs.

Stock and adapted runs passed 370 store tests with 5 ignored and 887 core
tests with 19 ignored. Release checking passed. The 4,003-program sample
and separate 200,000-program wide test matched in all eight categories.
The 182 assigned cases included 181 direct K callers and one Rust-only
judge. Its two obsolete inputs run separately in the K delivery checks.
All 17 sets of runtime controls passed. Each native arm and Node Wasm
passed 53 tests, including 6 new boundary cases. The four generated
comparisons ran a million cases each. No test was skipped for time.

## G2 — reject a deleted K call

Before the fix, removing `gs_guard_watch` and using the equivalent Rust
expression let instrumentation return 16 entries. The edited source was
its own expected list. [The integration check](oracle/adapter/integration.py)
now requires an independent set of 6 guard, 10 hold and 1 refusal entries.
It checks each module before Cargo runs, checks the generated wrappers,
then requires a probe for each of the same 17 entries.

The default preflight removes each call in turn. For A1 it substitutes
the reviewer's Rust watch decision. All 17 omissions were refused. A1
now fails with `guard.rs missing ['gs_guard_watch'], unexpected []`.
The runtime controls still check a skip, a discarded call, a wrong
successful answer and a correct Rust answer substituted after K. The
identical-answer control needs a forwarding witness in addition to the
Rust assertion. The probes cover the first selected invocation per entry.

## G3 — distinguish lending at zero and one terms

The [boundary tests](oracle/review/lending.lsrk) exercise a read over a
mutable query and a mutable query over a read query. They run with the
check enabled and with the owner flag used by NoHoldCheck and
NoQueryHoldCheck. Each case checks rollback and release. With the fault
enabled the empty-shape writer still conflicts. The one-term writer can
overlap and takes slot 1. With checks enabled both conflict.

The default check runs three new tests on both the arena and bounded
implementations, including Wasm. M5 changes the lending predicate to
accept one term. Two tests failed in each mutated implementation. M11
changes the release bound to permit the first invalid slot. The new arena
test caught the resulting out-of-bounds read. That check covers the
owner's sentinel contract even though the Rust adapter never supplies
such a slot.

For a direct comparison, `./check.sh lending` compiles the original Rust
`holds.rs` with debug assertions and a fixture column present at row 3.
It compares all [eight outcomes](oracle/review/lending.json) and releases
against the generated K owner. This supplementary check uses the private
owner's `check` argument directly. The integration run exercises the
public fault injection paths with the real columns.

## G4 — replace unbound sweep evidence

`./check.sh audit` ran five fresh sweeps with `kmutate --fast`, seed 1,
one job and at most 40 faults per file. The [fast replay](oracle/review/extended.py)
reads K and fixed observations from the mutation copy. An unchanged
control must pass. Each surviving fast case also runs the three native
arms. No mutation timed out.

| File | Seeded | Refused | Equivalent |
| --- | ---: | ---: | ---: |
| stack | 40 | 39 | 1 |
| bounded | 40 | 40 | 0 |
| presence | 40 | 40 | 0 |
| location | 36 | 34 | 2 |
| refusal | 40 | 38 | 2 |
| Fresh total | 196 | 191 | 5 |
| Unchanged guard, owner and notice | 120 | 114 | 6 |
| All eight | 316 | 305 | 11 |

The [current report](audit.json) has reproducible per-file hashes for all
eight. Its inputs include local tests, fixed vectors where used, shared
sources, vendored K and replay scripts. The check also compares compiler
and Rust pins and requires [a reason for each survivor](mutation-survivors.tsv).
Changing any one recorded file hash failed validation. The historical
JSON is excluded from the check. The three already verified files were
reused with matching inputs.

## Other observations and remaining scope

The base files match snapshot 007. The group has no stale-base entry.
The shared data reader and codec predate the absolute cursor change.
The group's text and receipt operations come from unchanged modules.
The shared vendor update belongs to the lead and is recorded in
[NOTES.md](NOTES.md). No floating-point parameters or serde paths occur
here. The joined K build and mutation cache check ran with `LANE_ROOT`
and `RUST_TREE` unset.

Rust retains typed column and location roots and lends presence words.
It projects the guard's typed references, runs component methods and
destructors, and handles unwinding. It copies K-selected message spans
and raises the native panic. The Wasm last-receipt replay tests bytes
through the trap request. The actual shipping trap was outside the
rung-3 run. The [three reproducers](repro/) and lane BLOCKERS.md describe
the limitations. The compiler's numeric records and named K functions
cannot retain those Rust borrows or invoke arbitrary trait bodies.
