# Core data research draft on arena admission

**Type:** RFC
**Status:** Superseded by compiler Update 2
**Systems:** Language, Compiler, Verification
**Author:** Codex
**Date:** 2026-12-15
**Related:** LLP 0042

[observed] The 48-byte reproducer passed both cases on native O3,
ASan/UBSan and Pilot after Update 2. Keep the application slot limit
for transaction admission. No new language change requested.

## Original proposal

[inferred] Define the nonzero argument of arena_new as a limit on the
logical byte length of the arena. Apply admission to every push and
fill before checking inline space or growing backing memory. Keep zero
unbounded. This needs no new syntax. No compiler changes in this lane.

## Evidence and impact

[observed] On dc92ac9b, two pushes of a 48-byte record into a 48-byte
budget succeeded on both native builds. Pilot rejected the second.
The reproducer is in the lane's BLOCKERS.md. Draft publication needs
the same visible refusal even if an allocator offers spare space.
The experiment checks a logical ticket limit separately in cd_stage.

## Contract

[inferred] Test the prospective length against the floor of budget
divided by the element stride. Use the verified layout on each target.
Reject counts outside u32. An admission refusal leaves length and
published contents unchanged. An allocator can still refuse below
the limit. Clearing or popping returns logical capacity. Physical
backing bytes and unused inline capacity are separate costs.

## Alternatives and tests

[inferred] A separate quota on heap allocations could cap resident
bytes but would let an inline threshold change visible application
behavior. Keeping explicit element limits at call sites works today,
at a cost in duplicated checks. Compare both policies on native and
Pilot with a one-byte element, a padded ticket, a zero budget, exactly
one element, an inline boundary, a failing fill and retry after pop.
Compare optimized tree and ticket workloads with and without a budget.
Do not remove the explicit lane check until the contract is tested.
No review or adoption is claimed.
