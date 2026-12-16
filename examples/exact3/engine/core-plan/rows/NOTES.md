## Join

The frozen layouts suffice for the first slice. No changes requested.

CpRowsIndex uses the K ordered map in vendor/core/ordered.lsrk and
CoreColumnRead from its original type file. join.txt also supplies
core-data projection and core-regions delivered. The standalone join
expects the existing parent providers for base_validate, cd_cell,
CE_BAD, CE_SPACE and ce_instruction. Keep each root with its owner.

## For the lead

Use the existing CpRows, CpKept and CpRowPatch layouts. The remaining
request is for operations on their handles. Supply one live generation
for CpKept.item/key and CpRows.context per mounted session. Provide
borrow and release for arbitrary Value including heap identity, keyed
collection rows (parent, slot and generation), Scope read sets with
save/restore, render callbacks with nested frames, and Instances.patch
with commit or discard under the session. A page landing needs its
suffix, read cell and mutable ledger until the append comparison
completes. This overlaps the parent NEEDS.md requests for exact-plan,
exact-core, exact-core-eval, exact-core-regions and exact-core-data.
Keep the owner lifetime separate from the session until those loans
exist. No frozen declaration change.

The joined graph now uses the parent core-eval ce_equal provider.
CpRowsPayload and CpRowsPatch are private owners. The latter holds
survivor spans, insertion descriptors and the complete insertion text
pool and needs no shared patch storage. The existing typed candidate
loans are sufficient to return str views to Rust.

The mounted-region change is exercised by oracle/mounted.lsrk against
the lead's shared/mounted.lsrk. The session bridge supplies member 2
for kept and member 7 for positions at the state and settlement
callers. FNS receives that selection as a typed loan. A patch
preserves the provider, whole changes replace rows and live together
and the callback table stays on the original links. This group does
not construct another mounted region in the product adapter.

The shared build includes the plan reader and layout but omits
plan_bytecode_page_derive and its private decoder. Use the prefix
cp_rows_plan_ for the missing operations until a shared copy is
available. oracle/source.py checks the private projection against
the vendored definitions. If the parent begins selecting all of those
symbols, replace the projection with the shared plan reader. The book,
forest, evaluator and region links must agree on the outstanding landing
and result lifetime.
