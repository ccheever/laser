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

The group now calls the published pixel and setter operations from
shared/linked/relative.lsrk and imports KsRowValue from shared/types.lsrk.
The shared setter owns admission, early exit and the single-bit selection.
When it asks for equality, ks_storage_resolve compares the actual typed
Number, Dimension::Points or LineHeight::Length and resumes the shared
setter. It leaves equality for other converted types with their owners.
Numeric inputs can produce e.g. a grid placement, fixed color or dash
array. Those need the open typed_equality provider as well.

The root oracle writes its relative adapter after every group overlay.
To run this continuation in the root, add the following at the end of
the integrated branch in oracle/writers.py, after writing k_relative.rs.
The group check already runs it there in its disposable workspace.

```py
runpy.run_path("storage/oracle/overlay.py")["bind_resolved"](dest)
```

At 9103dc16d5 two environment callers pass an obsolete second argument
to calc::bridge::flattened. Update environment/oracle/env.rs to pass n
alone and environment/oracle/cells.rs to pass only the resolved comparison
node. The group runner adapts exactly those two calls in the scratch
overlay when the one-argument signature is present. It records the
affected files in setup.flattened_callers.

The following operations are still needed to retire the Rust owners.

* OrdinaryRows, ColdRows, RareRows and AnimationDeclaration each need
  a stable typed owner behind KsRows, including initial versus allocated
  state. Supply acquire, share, detach on write, release and rollback for
  the child handles of each block. Keep rare and cold holds across an
  ordinary detach. The public rows() returns an actual borrowed Arc.
  Specify how the host pins that identity and synchronizes DerefMut edits
  before the next projection. A first/count/refs triple cannot observe
  direct writes through a retained Rust reference.
* StyleProps and RowValue need the open row_projection operation.
  Resolve a source and row handle to a typed immutable loan,
  return the correct borrowed or cloned variant, and stage typed writes
  with the relative and kept-color owners before publishing either mask.
  Specify the mutable borrow and commit scope for the with_rows FnOnce callback.
  The shared snapshot has no callback or lifetime protocol.
  Update 6 permits a named, module-local K operation. It cannot
  capture a Rust closure or its borrowed environment.
* InheritedStyle needs typed_equality and retain/release for the 20
  inherited child values. A row ID can refer to different values in
  two source styles. Copying that ID does not keep either value alive.
  K stores and compares the other 43 fields inline.
* Relative needs an owner for the sorted allocation and a way to acquire
  and release FontMath comparison handles across copies and replacements.
  The merge consumes borrowed KsRelativeEntry arrays today. The adapter
  keeps each comparison alive until the output acquires its own copy.
* The StyleId, StyleMask and exact_schema vocabulary provider entries
  remain open in SEAMS.tsv. Bind the typed reexports and ordinal-to-name
  conversions before removing the Rust schema facade.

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
detach, compare and release operations and a view tied to the source
snapshot. A row ID alone cannot own an Arc, callback or borrowed Rust
enum. Keep those carriers in the original host until all child owners
provide that contract. No temporary declaration was added to types.lsrk.

### Replays and limits

Keep the generator fixture named storage when adding the group fixture.
The group includes it in tests() and restricts focused() to the eight
production modules. The group runner separately probes the schema exports
from the actual production join. Its integrated Cargo pass uses
release optimizations with link-time optimization disabled to bound
resource use. Rerun the group's check after changing compiler, target
policy, snapshot, group sources, or adapter.
