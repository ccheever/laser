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
