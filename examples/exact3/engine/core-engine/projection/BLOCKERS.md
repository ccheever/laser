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

```text
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
```

The pin and fixture are left unchanged. The remainder of the engine's
typed row construction and structural handoff still relies on the Rust
ReaderProjection, NodeNumbers, HostRow and native table callbacks. The
core scene group lists scene_names.rs as untouched. The routes group
is absent at the first merge. Projection supplies a local order and
entry selector with reader loans. No complete standalone live engine
or fully K-owned scene payload store is available through those loans.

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

## Remaining ownership by file

* image_sizes.rs needs a live CoreSession reader, a held NodeNumbers
  index, the painter's typed media values, a mounted viewport and
  atomic set_intrinsic_sizes. The local K index and decision buffer
  are real. The engine still supplies these loans, the source resolver,
  typed tables and application of the session change.
* publication.rs still depends on typed HostRow, Site and scene side
  stores, the number map, native and route payloads and publication
  lifetime. The landed paint, fields and native kernels join with
  projection. They do not expose a complete live projection epoch
  or a transferable scene owner. The routes and publish group
  directories are absent at the last merge.
* publication/structure.rs needs those same stores for numbering,
  run gathering, native change assembly, menu staging and install.
  K cannot yet transfer a completed candidate to a live K publisher
  in this graph. The group uses the Rust install boundary in scratch.
* Both assigned test files run against the adapted engine. Their
  remaining integration gate is the package failure above and the
  incomplete bypass of the three source files.

These are integration and remaining porting gaps. They are not
claims that further algorithmic work is impossible in K. The ownership
split keeps the other writers' storage and fixture files outside this
group. No change to shared types is requested.

## Update 6 ownership boundary

### publication.rs (1,497 assigned lines)

The outstanding capability is a persistent, typed scene-row loan across
publication and acknowledgement. Staged::install and the publisher use
the same items, including their child lists. The K staging arena now
keeps the entire changed node and its child descriptor until transfer.
The lead's CeStaged and CeProjection expose table handles. No landed
owner resolves those handles for native, dialog and publisher consumers
across calls. A direct public record with borrowed children cannot
provide that lifetime. The proposed lead API uses owned handles instead.

Run `laser check repro/publication.lsrk` at 335a4d45.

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
the distinction at 335a4d45. Run laser check from repro/.

```text
check structure.lsrk: FAILED (2.81 ms, 1 diags, 0/0 checks deleted)
  [LSR1012] Error line 3:2 (132..143): cannot move caller-owned parameter `rows`
    hint: Declare the parameter `move` to take ownership.
structure_move.lsrk: K line 2: expected parameter or edit parameter
```

The K planner owns the candidate order and sends ranges and indices
back to the existing published table owner. Host code still gathers
the live mounts and applies transfers, staged numbers and typed native
updates. A shared K owner accepting pool handles could close this gap
without arena-valued exports. Its absence holds the entire row below
complete, including the algorithms already ported.
