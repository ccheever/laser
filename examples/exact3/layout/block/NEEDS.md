# Dependencies for shared block types

No missing type from another crate blocks a row. The alignment table
and frame registration belong to block. Style, writing mode, geometry
and layout units come from the vendored layout API and unit sources.
The host supplies borrowed trees, solver registrations, font services
and handles to its own graph. No replacement declarations are needed.

The outstanding test in products is a host linker dependency. A GNU
LLD link map and a host able to execute its binaries are needed for
`layout/block/tests/paid_by_use.rs` (278 lines).
