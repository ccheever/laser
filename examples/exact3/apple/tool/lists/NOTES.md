# List fixtures

The order file lists only group production sources. Test-only joins use
the existing devices and selection sources. No new shared layout.

## For the lead

No record change requested. The simulator fixtures require owned devices,
including the dedicated XCTest driver and a local paging listener. This
group has no allocation of a live device. Keep live coverage separate.

The original direct_list helper at nested_paging.rs:216 fails against
nested_paging/app.contract. Its wrapper and else strings both omit
the trailing colon. The original assertions are preserved.

The scratch adapter reuses selection/queries.lsrk and properties.lsrk.
It adds no new shared entry. The simulator event runner uses the existing
devices order and checks the base snapshot before joining.

All 13 positive cases in list/row_recycle.rs reach the missing
Reports.swift anchor in tests/list/row_recycle/xcrun.py. It expects
`let (header, offset) = (snapshot.header, mainAxis(scroll).offset)`.
The wrapper exits before Swift compilation. Keep the pinned failure.

Stock exact_native nested_paging/engine.rs fails at line 23 with
app-manifest. The supplied app.id is "nested-paging" and the validator
requires at least two dot-separated components. The contract-only
selection case passes. A separate engine experiment uses that case's
compile entry. Both original stock and linked cases keep compile_path.

After de8eddd4b6 the replay also calls the products directory writer
and the Swift row-raster decision on the original test names and two
app manifests. These are test-only joins. The lists production order
has no new import and needs no record changes.
