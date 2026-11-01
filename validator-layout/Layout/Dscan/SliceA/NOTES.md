# Slice A: universal entry transport

[observed] Scope: new files under `Layout/Dscan/SliceA/` only. The frozen
statement is `Layout.Dscan.EntrySlice`; the exported theorem is
`Layout.Dscan.SliceA.proof : Layout.Dscan.EntrySlice`, with no extra hypotheses.
Its expansion is `∀ c, check c = true → ∀ e : Entry c, Nonempty (Pairing e)`.

[observed] Governing context: `llp/foundation/` is empty; LLP 0000 and the
current design remain Draft. The relevant boundaries are
LLP 0002.003#31-the-theorem-and-its-trusted-base and
LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary, with implemented
dscan evidence at LLP 0002.003.001#714-the-direct-scan-image-proved.
`SPLIT.md` and all four frozen statement/assembly modules were read before
implementation. `llp-orient` and `style` were read. No document changes or
process additions are needed; the orientation hand-off is none.

[observed] `Entry.lean` adapts the image-specialized `SClean.ReferenceEntry`
pattern. `SClean.Fresh.interval` supplies fresh space away from the six fixed
regions, the current image and the host return. The checker bounds the target
image below 2^32 bytes, so all eight forbidden regions satisfy the existing
freshness theorem. `overlay_placed` supplies actual old-image placement;
`preserve` retains every fixed-region byte. Entry registers, SP, flags and all
vector registers are inherited directly from the supplied target state.

[observed] `Contract.lean` adapts `SClean.ReferenceContract` to arbitrary
layout entries and the old dscan artifact. Its reusable results establish
region validity, pairwise compatibility, source/padding-byte preservation and
`Contract.admitted`. Canonical placement supplies the pool-byte contract.

[observed] `Pools.lean` identifies the exact old and relocated target pool
placements. `SClean.PoolBytes.matched` proves equality through the same
309-byte constant declaration. Readonly pool-region membership proves pool
ghost equality. No suffix padding is admitted as pool data.

[observed] `Policy.lean` constructs the exact required policy. `slots_separate`
uses the existing link-offset bounds and alignment to separate every pair of
eight-byte windows. `slots_avoid_pool` uses actual input-contract frame/pool
separation on both sides. The kept domain and complete saved-slot list are
exactly those in the frozen `Pairing` fields.

[observed] `Proof.lean` uses `SClean.InitialGhost.initialized` to preserve all
fixed-region entry ghosts, constructs a `Pairing` and exports `proof`.
`#print axioms proof` reports exactly `[propext, Classical.choice, Quot.sound]`.
There are no open goals and no uses of `sorry`, `native_decide` or `bv_decide`.

[observed] Validation: all five local oleans were removed and rebuilt serially
inside `validator-layout/`, under the required guard, with `LAKE_JOBS=1`,
`LEAN_NUM_THREADS=1`, `lake --offline env lean -M 30000 -j 1`. All five builds
passed without warnings or errors in 13.92 seconds; maximum reported peak RSS
was 2.98 GB. Logs are `raw/A-clean-Entry.log`, `raw/A-clean-Contract.log`,
`raw/A-clean-Pools.log`, `raw/A-clean-Policy.log` and `raw/A-clean-Proof.log`.
The four frozen source SHA-256 values match `SPLIT.md`. Git reports only the
new slice directory. No existing source was edited, no commit was made, and
`npm run check` was not run, as requested.

[observed] Start: 2026-11-01T17:01:32Z (`date -u`). Clean proof build completed
at approximately 17:08:26Z. Notes/handoff timestamp: 2026-11-01T17:09:08Z.
Elapsed wall time through this timestamp: 7 minutes 36 seconds.
