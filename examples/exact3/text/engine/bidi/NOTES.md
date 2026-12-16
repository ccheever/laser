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

The bidi and sequence sessions use shared/levels, shared/isolates and
shared/checkpoints. te_seq_collect reads the aligned rows, te_seq_mate
reads the matching PDI, te_seq_poll spends and resumes the shared
schedule, and te_seq_scatter updates the level row in place.

The CSS input uses shared/flow and shared/columns including source ranges
and style IDs. The session uses shared/projection for visible offsets and
strict CJ classification, shared/checkpoints for scheduling, and
shared/breaks with separate history IDs. The session exports UTF-8 for
Shaper and returns the restored offsets for each received segment.
The combined adapter converts the three u32 history fields with the
parent's te_lb_restore. The full group check writes evidence to scratch.
