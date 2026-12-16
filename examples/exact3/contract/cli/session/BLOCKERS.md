# Incremental compiler session

## Shared Kept follow-up

K validates the retained slot, checks a single file root against a
sealed local header, publishes the row and chooses the returned
types, expansion and scan. The parser and checker still return Rust
objects at lowered.rs:735–894. Their full syntax and type tables are
unavailable there. The shared handles cannot implement a mutable
Rust Option loan at session.rs:166, structural comparison or typed
clones. [The requested interfaces](NOTES.md) also ask the shared owner
to confirm that no header outlives a save. The u32 cursor renews at
4294967294 on that assumption. None of these rows meets the full
ownership or refusal gate.

## Remaining work by file

Each row stays partial as a whole. The last numeric column counts the
lines of Rust that still do the work for want of the named capability. A partial
row also contains work that K already owns. All locations refer to
contract/cli at fa6a2bcc. Run `laser check NAME.lsrk` in a scratch copy
of [repro](repro) beside the unchanged ../shared.lsrk. The
[diagnostics](oracle/failures/ownership.txt) were first taken on 335a4d45
and all five still fail the same way on 3214567e.

| Path | Row lines | Capability that stops it | Lines it holds back | Repro |
|---|---:|---|---:|---|
| src/session.rs | 390 | A synchronous callback that may edit a record and capture caller state. observe_source_paths (41–54), with_cx (171–188) and edit_design_token's publish (317–325) take FnOnce from Rust callers. Update 6 operations take only scalars and scalar slices. Beside it, the compile entry points at 190–369 return other crates' values (Plan, SourceMap, CompileError, PortCompiled), and retained_mut (165–168) lends a Rust Option. | 41 (callbacks). 180 of entry points and 4 of Option also wait on their producers. | [session.lsrk](repro/session.lsrk) |
| src/retained.rs | 264 | An opaque, host-owned handle with clone, compare and release. Kept (17–24) holds File, Strings, Types, Expanded and DesignScan, and verify (136–147) compares Types by Debug text and Expanded by ==. Types holds a private Arc of Mutex (contract/types/src/lib.rs:215). | 20 | [retained.lsrk](repro/retained.lsrk) |
| src/cache.rs | 248 | The same opaque handle for parser and Forma objects: CachedFileUnit (25–28), parse_unit's File clone, remap_source_id and summary (105–161) and parse_design's Arc of Design (176–201). K owns keys, digests, counters, eviction and lease moves. | 87 | [cache.lsrk](repro/cache.lsrk) |
| src/cx.rs | 143 | A K overlay store that the resolver and edits accept. CompileCx's fields (19–28) and the overlay lookups (37–46) must stay a Rust BTreeMap while paths' resolve.rs adapter and edits.rs (691–695, 850–858) take that type. The exact interface is in NOTES.md. canonicalize, symlink_metadata and is_dir stay in Rust as OS calls. | 20 | [cx.lsrk](repro/cx.lsrk) |
| tests/incremental_session.rs | 473 | A joined K compile driver, which PLAN assigns to the driver group, whose lib.rs is still partial. The eight cases pass natively through the adapter. | 473 | [incremental_session.lsrk](repro/incremental_session.lsrk) |

The examples describe missing foreign values and borrowing operations.
See [the lead notes](NOTES.md) for the shared modules now used at
03cc742837. All four rows have shared K owners for part of their state.
Private compiler objects, cross-call ownership and some callbacks
remain with Rust.

## Friction

- A shorter slice of record rows for the retained-cell test failed on
  `rows.as_slice().take(0)`. The short case now passes a separate
  `FixedArray[CliKept,1]` for a slot at index one. A dynamic prefix
  operation on record slices would match the existing scalar form.

- Update 6 accepts named private scalar operations. The Rust observe_source_paths
  closure captures state and edits a record. Use a borrowed suffix per nested frame and finish it before
  the parent resumes. The ideal call would borrow a scoped callback
  with the same synchronous edit restrictions. This is a known limit
  (WORKAROUNDS 15–17). No compiler change required for this trial.

- Taking a shorter live bitmap with `live.as_mut_slice().take(rows+1)`
  lost mutability. I passed the whole array and bounded indices by
  `ends.len-1`. A mutable prefix loan would express that limit locally.
  The compiler messages are in session/oracle/failures/path-loan.txt.

- Update 7 resolved the imported CliRange array limit shown in
  oracle/failures/rows.txt. The native vectors now use
  `var rows: FixedArray[CliRange, 8]=fixed_new()` with `rows.as_mut_slice()`.

- The Wasm build of test_cli_cache_production_size needed a 98,576-byte
  stack frame. A project with shared arenas rejects a custom linker stack
  size. The same production-table procedure accepts a 12,297-word linear
  memory loan. A selectable Wasm stack for module builds would allow
  the original fixed-array test without a second wrapper.

- The ABI permits Copy rows and slices. It cannot hold a private arena
  of foreign owners over a host callback. Reconstructing a temporary
  arena from two active slots means reserving 1,024 or 2,048 entries on
  a lookup. A borrowed mutable table window with a call-scoped lifetime
  could expose only those two rows to the shared transfer operation.

- A byte literal receiver in `b"x".take(n)` was refused as an unsupported
  call target. Binding `let x=b"x"` first allowed `x.take(n)`.

- Matching Rust's observed spelling took a hand port of ipnsort into
  observe.lsrk: about 150 lines of pivot tree, cyclic partition, heap
  fallback and a 192-word explicit stack, all to reproduce where an
  unstable sort leaves equal keys. I wished for a library
  `sort_by(edit xs: Slice[u32], cmp)` with a documented tie order that
  the Rust side could also adopt. The closure form is the existing
  function-argument limit above. Without it every comparator-driven sort
  is a private copy.

- Linking a Rust oracle against the pinned release rlibs fails with
  "could not parse bitcode object" unless
  `CARGO_PROFILE_RELEASE_LTO=false`, because LLVM 23 bitcode is newer
  than Apple ld's reader. check.sh exports it. oracle/pilot.py relies on
  that export, so running pilot.py alone fails the same way.

## Native imports

The joined module must put imports before its first declaration.
A reproducer for the group join is the following file next to shared.lsrk.

```
const CLI_SESSION_NONE: u32=4294967295
from "shared.lsrk" import CliCompileCx
```

The original join of observe followed by cx reported
`q.lsrk: K line 33: imports require a native K project or a script entry`.
Joining cache then cx reported
`K line 138: place native imports before all declarations`.
The Rust modules declare imports independently. I collected the sibling
imports in imports.lsrk at the start of order. An import-aware join can
do this without compiler changes.

## Callback and integration boundary

`laser check closure.lsrk` on 91ed8193

```
pub fn cli_apply(callback: fn(u32) -> u32, id: u32) -> u32:
	return callback(id)
```

```
closure.lsrk: K line 1: [LSR0005] expected type; found `fn`
```

On 335a4d45 the same file reports

```
[LSR0105] Error line 1:1 (0..59): function parameters require a private function. Export a wrapper with a concrete target
```

Making the function private still leaves a record-editing operation.
Run `laser check captured.lsrk` beside the unmodified shared.lsrk.

```
from "shared.lsrk" import CliCompileSession
fn cli_attempt(op: fn(edit s: CliCompileSession) -> u32, edit s: CliCompileSession) -> u32:
    return op(edit s:)
```

```
captured.lsrk: K line 2: use a scalar, Slice[T] or edit name: Slice[T] in fn inputs
```

The sources are session.rs observe_source_paths, with_cx and the
edit_design_token publication callback. A synchronous checked function
argument would express the borrow directly. K instead uses CliRequest
and CliCompletion and the observation suffix in observe.lsrk. Rust can
still run closure bodies until the driver's K continuation is joined.
There is no proposed language change beyond the existing workarounds.

## CLI integration

The unmodified case stack_depth::deep_whens_fit_a_small_stack aborts
with a stack overflow on both builds. The runner preserves the abort
and runs the other cases in a separate process. The test sets its own
thread size. Changing that limit, other packages or shared fixtures
falls outside this group. See REPORT.md for the full failure counts.

The control reproduced every one of the 118 ordinary failures at the
same panic location, plus the abort. The six affected targets are
compile_cost, it, llp1248_wave1, pages, ported and vnext. See the
paired output under oracle/failures. Each remains a rung 3 blocker
even though no failure was unique to the adapter.
