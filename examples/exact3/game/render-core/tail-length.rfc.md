# Keep the length of a derived slice through a chained call

**Type:** RFC

**Status:** Draft

**Parent:** [Render storage study](storage/research.md)

## Evidence

[observed] The sparse set in poses.rs has a 64-word bitset and one
population word per page. [The reduced example](BLOCKERS.md#derived-page-bounds)
verifies three of four sites. Introducing a named view and testing its
length again proves all four. The same issue affected membership,
first-run lookup and updates.

## Proposal

[inferred] Bind each checked tail temporary once in CheckIr. On its
successful edge retain the facts that base is at most the parent
length and that child length plus base equals parent length. Propagate
both directions of this equality to a following take. Stop at the
end of the borrow. This needs no new syntax.

## Acceptance

Require all four sites in the reduced example with checked arithmetic
and the production verifier. Exercise base zero, the final complete
page, one word short, an empty tail and a base outside the parent.
Check mutable and shared loans on native, Pilot and Wasm. Keep the
runtime guard wherever the requested length does not follow and keep
the alias rejection for a write through a borrowed parent. Compare
emitted guard counts on identical inputs. No speedup is assumed.
