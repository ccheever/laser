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

## For the lead on wide inputs

The group now feeds independent UTF-8 loans to a single job. Aggregate byte
positions for direction checkpoints and direct CSS are u64. Visual loans
use a host origin and K offsets. A Flow still uses the pinned items
representation with u32 cell starts and source ranges.

For mixed paragraphs exceeding the native per-arena bound, the shared
TeLevelRow, TeIsolateLink, TeBidiStatus and sequence APIs would need a
paged store with u64 indices, including u64 cell and mate fields and a
distinct absent value. The current owner cannot nest an Arena in an
Arena. See BLOCKERS.md. The parent runtime_calls audit should retain the
verify(expected,observed) check and remove missing_return_refused. This
group records observed calls and runs separate adapter controls.
