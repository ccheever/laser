# Projection

## Friction

Clang returned “unable to execute command: posix_spawn failed: No such file
or directory” on a wasm32 build of order.lsrk. The native group links
the pinned rust-lld under the versioned wasm-ld name in scratch. The same
recipe works here. No compiler change requested for that environment.

### Independent slice edits

The Rust splice builder fills two outputs. This K shorthand fails.

```text
pub fn two(edit a,b: Slice[u32]) -> unit:
    b[0]=1
    return
```

The combined verify JSON contained LSR1003, “cannot write to read-only
slice parameter `held`”, with “If mutation is intended, declare `edit
held`. Each parameter needs its own edit.” Write
`edit parts: Slice[u32], edit held: Slice[u32]`. I expected a grouped
edit to cover both arguments. Explicit edits are workable.

## Integration

Stock and adapted Exact3 both stop with status 101 on the contract test.
The audit gate compares the two compile failures by test and diagnostic.
It rejects differences and records the stock failure on a match.

```text
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
```

The pin and fixture are unchanged. Both assigned test files run through
the adapter. Reaching rung 3 still requires a clean whole-package run
and replacing the remaining Rust bodies.

### Aggregate adapter

The 253-input K graph checked successfully. Generating the lead's
separate publisher queue in an adjacent adapter probe failed at
aa4e82d684. The source lost shared definitions during import removal.

```text
native K build: LSR0101 unknown type `CeShown`
LSR0101 unknown type `CeSpan`
```

The publisher group's source_code() provided the missing definitions
in scratch. See NOTES.md for the installation order and remaining
publisher service hooks. The group adapter runs independently.

### Calling conventions and target selection

The public rank helper first failed with
`error: projection.ce_projection_rank: Wasm Arena, Pool and Handle values must stay inside a call. Export a function that operates on caller slices.`
I wanted module visibility without ABI exposure. The private sorter now
operates inside the joined program. When passing a slice to the session
I wrote `a.snapshot(shown.as_slice())` and hit LSR0108. The named form
`a.snapshot(shown: shown.as_slice())` works. I expected the single
argument to be unambiguous.

Combining `--target=native64` and `--owner CeProjectionSizes` gave
`--target requires check, verify, build or native test on a source file`.
I wanted to keep the target explicit. The harness verifies native64
explicitly and builds the owner on the native host with no target flag.
Wasm uses the regular wasm32 build and creates sessions inside tests.

### Borrowed reader fields

The Rust image row builder holds a TextNode while asking the style
reader for paint. A direct model of a borrowed byte field fails on
335a4d45. I wanted a temporary view that would expire at the end of
the walk. I used validated offset and length pairs instead.

```text
record CeProjectionText:
	text: Slice[u8]
```

```text
check loan.lsrk: FAILED (0.15 ms, 1 diags, 0/0 checks deleted)
  [LSR1001] Error line 1:1 (0..24): record `CeProjectionText` field `text` stores a second-class view type (violates Law 1/2)
    hint: Keep the storage separate. For a slice, store an offset and length as integers, then check them against the original storage when borrowing again.
```

Rust resolved_image_source selects a function pointer and passes it
to TextNode.image. A proposed callback field to borrow reader access
gave the following diagnostic with laser check.

```text
record CeProjectionReader:
	read: fn(u32) -> bool

cb.lsrk: K line 2: expected one typed field per line
```

Reader facts are supplied synchronously with integer IDs. The compiler
also rejected an output parameter named `out` with “invalid lowered Beam
[LSR0002] expected parameter name; found `out`”. The tint writer uses
`edit result: Slice[u32]`. None of these spelling or lifetime limits
prevents computing the decisions from borrowed inputs.

### Record prefix and archive integration

The provider indexes a prefix of a record slice. In the test,
`rows.as_slice().take(3)` failed with LSR0107, unknown method take.
I used an exact-sized fixed array and copied the three live test rows.
The production adapter truncates to the count returned by K.

Flattening shared functions into a scratch file initially exposed a
borrowed arena at the Wasm ABI. The lead's join removes the public
modifier for those internal calls. The standalone join does the same.
The first native link reported duplicate symbols for laser_ce_built_begin,
laser_ce_fence_store and laser_ce_fence_read. The second owner archive
now uses `--symbol-prefix ce_projection_epoch_`. A joint native owner
build could expose both sessions with a single copy of the helpers.

The full production manifest at 03cc742837 failed before the projection
group is added. The lead assembly reports the following error.

```text
ValueError: CeProjection declared in types.lsrk and snapshot/mount.lsrk
```

Resolved in the lead's join by renaming the private owner. The
253-input production assembly at aa4e82d684 passed laser check.
Linking and running all adapters is a separate integration step.

## Remaining ownership by file

The following line counts include implemented subsets and denote whole
files withheld from complete credit. The small examples show limits on
direct representation. Shared handles work for the new descriptors.
Their backing scene data and engine transactions still need providers.
See NOTES.md and the open dependencies in ../SEAMS.tsv.

### publication.rs (1,497 assigned lines)

The outstanding capability is a persistent, typed scene-row loan across
publication and acknowledgement. Staged::install and the publisher use
the same items, including their child lists. The K staging arena now
keeps the entire changed node and its child descriptor until transfer.
The K owner now holds the descriptor and span pages. CeStaged and
CeProjection expose handles. No landed
owner resolves those handles for native, dialog and publisher consumers
across calls. A direct public record with borrowed children cannot
provide that lifetime. The proposed lead API uses owned handles instead.

Run `laser check repro/publication.lsrk` at 3214567e49.

```text
publication.lsrk: K line 4: public record fields require a fixed-width integer, float, bool or shared record
```

The 1,497 lines are held back from whole-file credit. They include
implemented portions. This diagnostic concerns direct borrowing.
Neither this nor the other repros rules out an integration based on IDs.

### publication/structure.rs (1,372 assigned lines)

The missing capability is one move of a fresh row arena into the held
scene owner on acceptance. Built::install transfers spliced items and
their typed side stores, including nested payloads that keep their
storage. Caller edits in K are possible within one call. Returning a
borrowed arena for the next owner is rejected. The suggested consuming
parameter spelling also fails at the K parser. These two files isolate
the distinction at 3214567e49. Run laser check from repro/.

```text
check structure.lsrk: FAILED (0.25 ms, 1 diags, 0/0 checks deleted)
  [LSR1012] Error line 3:2 (132..143): cannot move caller-owned parameter `rows`
    hint: Declare the parameter `move` to take ownership.
structure_move.lsrk: K line 2: expected parameter or edit parameter
```

The K planner uses CeBuilt to select keyed bindings and sends ranges
and indices back to the existing published table owner. CeBuilt has
no staged numbering handle. Host code still gathers
the live mounts and applies transfers, staged numbers and typed native
updates. A shared K owner accepting pool handles could close this gap
without arena-valued exports. Its absence holds the entire row below
complete, including the algorithms already ported.

### image_sizes.rs (674 assigned lines)

The missing capability is one checked transaction on the live
CoreSession. Its resolver must lend the current source and mount and
accept the complete set of slot, width, height and clear operations,
or leave layout unchanged. K checks the active projection token and preorder child ranges
and owns the ordered dimension rows,
their generation checks, retirement and the local batch commit. Rust
still resolves the live reader and calls set_intrinsic_sizes before
that commit. The K owner cannot capture a foreign session in a stored
operation. A named function parameter only selects a statically
known body. This direct representation fails at 3214567e49.

```text
laser check repro/image_sizes.lsrk
image_sizes.lsrk: K line 3: expected one typed field per line
```

The lead's session handle could serve this function without storing
a callback. This missing interface holds all 674 lines below complete.
