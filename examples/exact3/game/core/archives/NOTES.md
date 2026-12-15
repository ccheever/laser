# Integration

Use the production files in join order, after base/join, base/data.join
and saves/head.lsrk. The standalone command assembles those inputs in
scratch. The combined build should supply each once. Private archive
values never carry Rust pointers. A decoded root owns offsets into the
original immutable bytes. Pass those bytes and the matching expanded span
tape together to gc_assemble_autosave. gc_compact_save accepts the wire
bytes directly. Both write into unpublished caller loans.

The host application still supplies typed Sim data, Store operations and
thread execution. The worker takes an exclusive queue loan only during
a transition. It must release that loan before invoking a Store or a user
callback. The native integration test is isolated under CARGO_TARGET_DIR.

## For the lead

No shared declaration changes requested. Keep gc_compact_save and
gc_assemble_autosave unique to Archives. The saved header reader comes
from Saves. Full replacement of the remaining Rust projections needs the
typed save/load, schema, registration and dirty-page interfaces and a way
to transfer a caller's once-only transform into a worker. See research.md.
