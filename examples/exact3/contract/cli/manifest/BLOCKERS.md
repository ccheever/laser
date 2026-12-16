# Contract CLI manifest

## Friction

* A mutation of the grant suffix scan changed `end-=1` to `end-=0`.
  The original `while end>=5` then made no progress. The check now
  uses a counted loop and `let end=message.len-i`. A reverse counted
  range would express the suffix walk directly.
* The entry reader has to spell `b.tail(t.at(i).v).take(t.at(i).size)`
  at each use because slices cannot be returned. A checked borrowed
  result whose lifetime is that of b would simplify these projections.
* Python splitlines also splits on U+0085, U+2028 and U+2029. Those
  characters occur in the Swift label vectors. The transcript reader
  must split only on LF.

## Integration

Stock Cargo tests fail in the pinned workspace. Preserve the full failure
set, compare by name, and withhold rung 3 on a nonzero suite.
The four declared_source cases require the compiler and formatter.
Their owner groups have not published a complete end-to-end K producer.

First audit output before the bounded loop and size helper
`40 seeded, 36 refused, 1 timed out, 3 SURVIVED`. All survivors
were in the name length overflow branch.

## Generated interop

The first adapter build exited 101 with `error: usage of an unsafe
extern block` and `error: usage of an unsafe block` (six errors in
generated bindings). Contract has #![forbid(unsafe_code)]. Compile
generated bindings into their own rlib like the lead. Keep the lint.

Second adapter build exited 101. The dependent could not find the
manifest_k library. Added the dependency directory to the wrapper.
The first full overlay ran 2,274 Contract passes with 117 failures.
The additional failure printed
`250 uses took 1.619961961s and 1000 took 7.611137718s: 4.7x for 4x the uses`.
Rerunning the unmodified growth binary passed all nine cases.

## Second and third runs

A fresh baseline with the scratch tree under CARGO_TARGET_DIR passed
2,274 and failed 117. The 24-method overlay reproduced every failure
and passed all 17 manifest and declared-source tests and all 19 dependent
tests. The additional stock failure compared to the first baseline was
`gallery::the_gallery_never_writes_over_the_apps_sources_nor_where_another_install_is_reached`.
The gallery fixture reports that it cannot reach its sources. The
first control build failed with `error[E0425]: cannot find type Value in
this scope`. Qualifying serde_json::Value fixed the control harness.

## Outstanding dependencies

* The active workspace reader and session hold file handles, policy
  limits and canonicalization. Their K joins are still partial. The
  manifest effect driver uses real workspace reads in the Cargo overlay.
* The check of imported accounts and source headers needs the complete
  syntax, source, grant and lowering walk. The standalone comparison
  uses captured compiler facts. The integrated calls still walk Rust
  compiler state.
* The specialized schema accepts the 40 patterns in the pinned app
  schema. The dynamic regex compiler and lazy schema introspection used
  by the private unit tests are outside that fixed vocabulary. No K
  regex provider supporting those tests was found.

The context mutation changed `if not tmp.push(0): return CLI_MF_FULL`
to `if false: return CLI_MF_FULL` at line 44. That left a busy
`while tmp.len<d.len` loop in the mutant. The owner now uses a counted
loop. A fallible arena operation that appends N zeros would replace
both the loop and the per-byte capacity check.

## Expanded integration

The 28-method stock and adapter runs each exited 101. Each recorded
2,273 passes, 118 failures and four ignored Contract tests. Their
failure sets shared 117 names. See suite-failures.txt under the
manifest group for each failure and the first diagnostic.

The adapter alone failed the publication recovery test in the full
run. The inotify constructor in tests/preflight/regressions.rs:766
reported `Too many open files (os error 24)`. An isolated run of
the same binary passed. Stock alone failed the action inference test
in the full run. Running the adapter test by itself failed in 5.41s
at tests/it/action_related.rs:47 with
`action parameter inference did not terminate: some(a{i})`.
The original integration difference remains in the evidence.

The expanded control build reported
`No space left on device (os error 28)`. A retry after free space
returned passed all 28 use checks and rejected all 28 bypasses.

The strings shim still needs a lossless directory entry identity
from the workspace boundary. Two invalid UTF-8 filenames can map to
the same displayed name. Captured reply vectors do not exercise that
case. The directory listing, policy and actual reads are Rust.

## Further friction

The context loop above needed a counted range to prevent a no-op push
mutation from hanging. The initial result was three seeded, two refused
and one timeout. Two further three-fault samples each reported two
refusals and one survivor. Skipping nested comparisons in schema.lsrk
and discarding an earlier read error in strings.lsrk needed more
specific inputs. The added cases compare dissimilar leaves under equal
keys and finish all file requests with a successful base table.
