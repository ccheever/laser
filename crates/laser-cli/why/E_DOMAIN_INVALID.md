Pilot refuses entry into a state generation invalidated by a trap.

[observed] Pilot's current runtime emits this code from its domain entry guard.
See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#10-errors-assertions-and-traps).

A trap can leave partially mutated state. Discard an isolated test fixture,
or reset a retained session before entering a fresh generation. Pending host
operations still need independent retirement; resetting state does not prove
that retirement occurred. Do not catch this result and reenter the damaged
generation.

Related: `E_ASSERT_FAILED`, `E_ASYNC_STALLED`.
