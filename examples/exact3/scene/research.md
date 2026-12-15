# Scene experiment

The first workload uses one million table numbers modulo 128 from the
LCG in oracle/main.rs after the key comparison. Compare wrapping sums,
alternate first position and discard pair zero. Nanoseconds per batch,
Rust release then K release, on the shared native64 host.

```
788793 1590635
789513 1854231
790385 1858217
789764 1853670
786099 1854301
781101 1857846
793691 1854340
784376 1586028
793610 1857826
```

Median 789513 vs 1854301. The input allocation is 4,000,000 bytes
shared, both kernels use scalar temporaries and zero heap. K includes
one ABI status check per value. Rust may inline. This measures a
boundary cost and gives no integrated replacement evidence. The 10130
mask and key pairs matched, both test functions passed on three arms
and Wasm and Lean approved 12/12 sites. Four mutations failed the tests.
The first driver link found rustc E0514, then E0463 and incompatible
panic strategies. Resolving rustc in the oracle checkout, including
Cargo's nested output directories and using panic=abort fixed the link.

## Reorder drop

The four strings fit a 1024-byte fixed array because no escape expands
beyond its source. K validates UTF-8, surrogate pairs and decoded
self-before, then publishes bytes with four exclusive ends and a
presence flag. Status 0 rejects, 1 succeeds and 2 requests more output
space. No allocation or string decoding in the host is needed by K.
The Rust driver checks results, unused capacity and sentinels. 20022
matched cases, four joined tests, nine rejected mutations, Lean
100/122 on both targets. The 22 residuals retain dynamic checks.
Differential testing takes valid Rust str inputs, so invalid UTF-8 has
a direct K test. No evidence yet on integrated event delivery.

## Pixel placement

The three pixel tests include the 96-node absolute edge comparison across
three scales and four offsets. Rust matched changed order on 400 steps
and all 13200 frame projections. A first combined loop produced
`scene.scene_update (function 24), declared on K line 322: Lean cutpoint check failed. Function not proved.`
Splitting rebuild, seed collection and invalidation preserved the tests
and recovered Lean replay (238/364 approved, 126 checked). K walks
reverse sibling links so dirty ancestors and descendants may overlap
without duplicating a changed row. Capacity stays with K's caller. The
slot representation still needs integration with arbitrary snapshot IDs.

## Catalogue projections

Both release rlibs matched all 600 role queries across the core and
image catalogues. The role list is local to this port, tied to the pin.
Unknown tokens return a status. Formatting a Rust error is still outside
the parser. All 1024 ImageStyle cases matched, including palettes
longer than three. The third swatch disappears in this case. Both
operations need only scalar temporaries and the supplied image row.
Nine tests, 16 rejected mutations and 304/443 Lean sites passed here.

## Producer

K owns the outbox state machine for nonzero canonical table identities.
The oracle compares current base, acknowledged content, taken content,
publication number and error category after each of 10000 seeded
operations. This includes duplicate acknowledgements, unaccepted
identities, retries and cancelling a pending offer. All matched.
No table hash or probability of equality is involved. Each identity
corresponds to one distinct text fixture. The result excludes full
table packing, live snapshot installation and arbitrary projection
callbacks. Lean approved 347 of 499 joined sites. The trace uses fixed
state and six result words per operation.

## Oracle transition

The merge to ede7efbc kept the initial compiler pin. The new Rust
recorder runs before any K build. It extracts the reorder fixture and
both native tab cases from the test sources, links the stock crate and
writes little-endian inputs and answers in scratch. The larger native
comparison remains supplementary. Until the new check script runs,
the ledger conservatively records no earned rungs.
