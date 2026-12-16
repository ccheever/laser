# Apple Canvas audit response

The audit of 9103dc16d5 confirmed both complete rows and both replayed
test rows at rung 2. The working branch now includes 31a620780c.
The [coverage ledger](coverage.csv) keeps those judgments. The group
still has one partial row, session.rs, with the engine and platform
dependencies described in [NOTES.md](NOTES.md).

## F1 · Vendor drift

I reproduced the assertion at oracle/assemble.py:13 before changing
the copy. I copied canvas/list.lsrk from the merged Canvas provider.
The staged definitions have identical bytes to those used previously.
The changed diagnostic and caller are outside the selected definitions.
The content checks remain enabled for every provider, including all
three base files against the newest snapshot, 007.

In a separate local sparse clone with these changes applied, I set
RUST_TREE to a nonexistent directory and used an empty build directory.
Both `./check.sh build` and `./check.sh quick` passed. The latter ran
215 cases per backend. The full check used the pinned Rust tree with
LANE_ROOT unset. It prints the actual Lean totals and includes them
in [evidence.json](evidence.json).

## F2 · Mutation provenance

Before the repair, sweep.verify reported “replay mutation inputs changed”.
I reran `./check.sh mutate` against the updated group.py. All 12 replay
mutations were refused. All five portable implementations also consumed
the changed vendor file and expanded replay suite, so their tables were
refreshed. The independent worker inputs matched their old hashes.

The two-job sweep uses `--fast` with a smaller fixed Wasm replay, then
the complete fixed replay if needed. It reads the committed Rust answers.
Of 92 new trials, 77 failed in the first stage and 12 more in the second.
The [three remaining changes](mutation-survivors.tsv) are equivalent.
Including the worker, the total is 105 refusals from 108 trials with
zero timeouts. Repeating the mutation command in the clone printed
`Swept []`. The [hash manifest](oracle/mutation-inputs.json) includes
the compiler, scripts, vectors, vendor files, joined source and results.

## F3 · Extra answers in the width fold

In [bounds.lsrk](oracle/bounds.lsrk), one nonempty job takes zero, one
or two answers. The single answer gives 1.0. Zero and two answers, or
a limit beyond the jobs, must return the explicit K sentinel 0x7fc00000.
Deleting the final count check failed test_apple_canvas_finish_answer_count
on Wasm. Unmodified K passed. This is a K loan invariant. The callback
interface in Rust cannot supply a surplus answer.

I also replayed the slower audit mutations on four focused cases.
Swapping inverse axes (M7), rejecting negative zero (M8), dropping the
surplus check (M15) and ignoring the last-segment flag (M16) now fail
the Wasm replay directly. The unchanged control passed. Removing the
explicit zero determinant test (M17) still passes because the next
finite check rejects division by zero with the same error. Its proof
is separate from the 108 sampled trials in the survivor ledger.

## F4 · Batch ordering

[The native driver](oracle/native.rs) retains 1,000,255 single-list
cases and adds a million seeded multi-list batches, 1,000 header-only
lists in one batch, and a zero-list batch. It compares each record scan,
the combined command order, all operand bits, and first refusal text
against the unmodified command module. Valid lists of unequal lengths,
an invalid width, empty input, and a truncated list appear in different
orders. The same buffers go through frame publication. There are
2,000,257 batches and 4,001,255 individual lists. These counts overlap.

## F5 · Platform-specific Cargo inventory

The old validator failed on a copy of the Apple result with the one
Apple-only settings test removed. The [new validator](oracle/integration.py)
uses the target vendor from `rustc --print cfg`. It checks both the
specific settings test's presence and the counts. Apple expects 42
default tests and 41 Canvas library tests. Other targets expect 41
and 40 respectively. Matching stock and adapted results by name,
including the complete failure set, remains mandatory.

I tested both inventories locally. The validator rejected a wrong vendor
and a missing additional test for each. The Linux inventory was simulated
from the audit observation. The live rerun was on macOS arm64.
See [the profile results](feature-evidence.json) for the stock failures
that keep the integration below rung 3.

## Follow-up on the partial session row

After the audit fixes in dafe1c53a6, I moved the plan surface walk
and DrawCarrier batch checks into K. The final run has 217 extended
cases per backend. It compares the selected names and the exact lookup
order for a million generated plans. Each of the 2,000,257 batches from
F4 also goes through the new worker callback and the pinned Rust loop.
The five joined portable mutation tables were refreshed for these new
tests. The replay and worker ledgers still matched. All statuses remain
at rung 2. See [research.md](research.md) for the remaining provider
boundaries and memory costs.
