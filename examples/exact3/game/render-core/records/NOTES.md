## For the lead

The root join.manifest() fails before building with
`AssertionError: game/render-core/src/faults.rs`. inventory.csv counts
238 lines there and values/coverage.csv counts 237. Please switch
inventory.csv and the 41,416 total in manifest() to physical line counts
as in BRIEF.md, or allow both conventions. The records ledger follows
the brief (3,527). The scoped driver checks records ownership and line
counts and uses GROUPS.tsv order with join.join and overlay.prepare.

The production and isolated joins omit shared/contracts/declarations.lsrk
and instance_rows.lsrk. Please include their provider closures in both
before passing RcPipelineBook and RcInstanceLook through to consumers.

RcOwnerChange currently has owner, part, scope and removed. Please add
a companion shared pose-use request with fields change: RcOwnerChange,
pose: u32, kind: u32 and index: u32, with kind 0 Sync, 1 Break, 2 Order,
3 Bound. Please supply the live scope and owner token resolver to both
records and sync. RcRecords needs a producer-issued epoch and scope token
at Store::set time. The current Store::set signature supplies neither.
A call-local fabricated producer would fail the identity contract. K now
publishes ordered action bits and the adapter transports the typed owner.

The stock release Store assertions at tests/unit/reaches.rs lines 225
and 233 fail on this pin. Both compare 1,168 with 1,152. The registration
test also needs the workspace's Bun 1.4.5, absent on this machine.
The combined adapter passes the field-sum check, but the 64-bit check
at line 233 reports 1,008 bytes against 1,152. Please decide the release
layout contract with the storage and upstream test owners. This group
keeps the original assertions and withholds rung 3.
