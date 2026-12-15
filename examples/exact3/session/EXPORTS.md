# Stable session K interfaces

Consumers import every record they name directly from its defining
file. Copy the files unchanged, keeping them beside each other.
Field order and names are fixed. All sizes and offsets are bytes
unless explicitly described as rows. These modules have no Rust
dependency. The tests in shared/tests run as a separate consumer on
native and wasm32. The root suite includes those cases too.

## Source paths

Import `shared/source_path.lsrk`. A `SesSourcePath(start, size)`
is a half-open range over an owner's byte pool. Both fields are u32.
The original Unix bytes are preserved, including non-UTF-8 names.

* `ses_path_new(at)` creates an empty range at the requested offset.
* `ses_path_store(edit row, edit pool, name)` writes the exact name
  at row.start. A short loan leaves the row and contents unchanged.
* `ses_path_matches(row, pool, name)` checks the stored spelling.
  For filesystem identity use the canonical name supplied by the host.
* `ses_path_temporary(row, edit pool, edit temp)` writes the temporary
  path after the original range. It applies the added edit extension
  to the last normal component, preserving the original on absence.

## Staging

Import `shared/staged.lsrk` with `SesSourcePath` from its own file.
`SesStaged(path, temporary, before, after, end, ready)` holds two path
ranges followed by four u32 fields. The preimage occupies [before, after)
and the replacement occupies [after, end). Only ready 1 is published.

* `ses_staged_new()` returns an unpublished image.
* `ses_staged_size(path, before, after)` returns a sufficient allocation
  in u64 given the three u32 lengths. Each loan must fit u32.
* `ses_staged_store(edit image, path, before, after, edit pool)` copies
  the two names and both source versions. A short loan is retryable.
* `ses_staged_current(image, pool, read)` checks the saved preimage.

Keep the image and pool together through the last comparison and
cleanup. No source or path borrow from the original caller survives
the store. Lease and permission handles belong to the platform host.
