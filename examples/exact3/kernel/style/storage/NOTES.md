## For the lead

The twelve paths now live in storage/coverage.csv. The aggregate
collector uses that source. Please regenerate the parent CSV after
taking the new group rows. The runner verifies the 2,231 newlines
against Rust and checks all group ledgers for repeated claims.

### build.rs

The K host entry now calls ks_build_file_start and ks_build_file_requests
from build_files. It publishes the path and request together only after
the path fits. The Rust host executes the requested I/O and retries the
same completion on short space. The published file protocol still has
no way to transport the parser's first error offset, expected kind,
field and reason. Those must be preserved while skipping unknown values.
A rejected raw schema currently has just one failure code.

Use the checked build sizes in storage/oracle/space.inc before allocating
the schema image. At a source length of 429,496,728 the image still
fits the binding. At 429,496,729 it requires 4,294,967,300 bytes.
Provide a segmented image, including a way to resolve offsets across
segments, before accepting larger schemas. The storage adapter now
refuses that request before allocating or narrowing a column length.

### src/lib.rs

The group binds the three typed message sites after the roles and
colors overlays. The dispatch provider renders them and requests the
lock, partial writes, retries, newline and release. The OS lock and
write calls are host operations. The public diagnostic function also
accepts arbitrary Rust fmt::Arguments. Kind 3 accepts only the resulting
UTF-8. It has no representation for borrowed format arguments, formatter
flags, user Display callbacks or their errors. Rust must still render
opaque dynamic arguments. Messages longer than a u32 span would need a
streaming interface. Preserve the lock across those callbacks.

### src/generated.rs

The snapshot now calls ks_style_props_row_projection for each inherited
ID. Each projection keeps the source borrowed. ks_storage_typed calls
ks_inherited_typed_delta with complete field streams for all 20 composite
children. A comparison identity comes from the live Comparison handle.
The two Rust values retain the actual owners throughout the call.

The pixel setter still uses the shared relative selector. Its scalar
continuation handles converted numbers, point dimensions and explicit
line heights. ks_storage_set_fields uses ks_style_props_typed_equality
for the remaining conversions and for pending changed_mask rows.
ClipPath and ShapeOutside already use ks_clip_equal and ks_shape_equal
on their private buffers. The other 35 variants use the field loans,
including grid tracks, gradients, filters, transitions and animations.

Please call the following once at the end of the integrated branch of
oracle/writers.py after writing k_relative.rs and installing roles and
colors. The group check performs this call in its scratch workspace.
The aggregate changed-answer test requires these runtime bindings.

```py
runpy.run_path("storage/oracle/overlay.py")["bind_resolved"](dest)
```

The remaining gap is lifetime and mutation of public Rust values.

* The hold_rows and block_pool operations can retain, detach and
  retire a K field stream. They cannot pin the borrowed Arc returned by
  Ordinary::rows, Rare::rows, Cold::rows or AnimationDeclaration::rows.
  Those references can outlive a K call. Direct DerefMut edits bypass
  the block tables. To transfer ownership we need an accessor contract
  that binds each live Arc to a block and synchronizes every such edit
  before projection, including edits made through a captured with_rows
  callback. A stand-alone table would leave the Rust payload authoritative.
* The borrowed comparison IDs are in the host intern table. byte_keys
  needs a mapping from those live IDs to retained K identities and the
  last-release hook for their real payloads. Stage kept colors, FontMath
  references and relative allocations together with all replacement
  child holds before either mask changes. Preserve unaffected rare and
  cold holds and unwind the staged holds if a child refuses.
* StyleId and StyleMask remain open in SEAMS.tsv. Keep the schema
  reexports and ordinal conversions until their owner publishes them.

## Joining

The root test map already uses the name storage for a generator fixture.
The group includes that fixture before appending its own tests. The
root oracle must also use the target-aware basis fixture and reference
described below on x86-64. The storage script runs the joint build
without writing any files in the parent directory.

## For the lead on signed zero

Pass the target policy through to the viewport owner. Call
`ks_storage_basis` with second=true on x86-64, false on arm64.
The group adapter does this in scratch. For the lead harness, install
the target fixture from oracle/target.py before harvesting and use
the installed viewport adapter when collecting required bindings.
The portable test still exercises both min and max on unlike zeros.
The calc writer can also call this entry when the target is supplied.

### Parser and payload boundaries

Please extend the shared JSON/schema failure result in build_input.lsrk,
build_shape.lsrk and the schema provider with the first source offset,
field, expected type and reason. Retain the offset across unknown-value
skips. The current -1 makes syntax, missing-field and type errors
indistinguishable. The storage probe records the Rust errors alongside
the common adapter result. The host should format the supplied error
rather than parse the bytes again.

For typed row retirement we still need each child owner's acquire,
detach and release operations and a view tied to the source
snapshot. A row ID alone cannot own an Arc, callback or borrowed Rust
enum. Keep those carriers in the original host until all child owners
provide that contract. No temporary declaration was added to types.lsrk.

### Replays and limits

Keep the generator fixture named storage when adding the group fixture.
The group includes it in tests() and restricts focused() to the eleven
production modules. The group runner separately probes the schema exports
from the actual production join. Its integrated Cargo pass uses
release optimizations with link-time optimization disabled to bound
resource use. Rerun the group's check after changing compiler, target
policy, snapshot, group sources, or adapter.

## Regression trace for the lead

In oracle/regressions.py check ks_clip_path_parse for the repeated
URL case. shapes/clip.lsrk calls ks_clip_path_grammar inside that
function. Only the outer binding appears in the Rust trace. Skipping
either ks_svg_paint or ks_clip_path_parse separately fails the actual
unmodified regression. storage/oracle/grammar.py checks both skips,
the other five regressions and the joined grammar call.
