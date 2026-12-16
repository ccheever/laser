## For the lead

The group uses the physical line counts required for this audit.
Please change the count in oracle/groups.py inventory from
`len(path.read_text().split("\n"))` to `path.read_bytes().count(b"\n")`
and reconcile the sibling counts in the same change. The current parent
check counts an extra field after the final newline in each file.
The three actual counts are 1014, 171 and 697. No schema edits needed.

The portable group ABI is in join.txt. The joined engine includes the
private session helpers from native.txt. The stage hook compiles
TeDirectionOwner and TeCssOwner separately from those same sources.
Keep the generated Rust libraries on the scratch dependency path. A
scratch-only build.rs supplies Cargo's direct crate search path.
The generated bindings own their slots and destruction. Both adapters
use the parent K BreakState representation when linked with core.
