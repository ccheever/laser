# Incremental compiler session

## Friction

- Update 6 accepts named private scalar operations. The Rust observe_source_paths
  closure captures state and edits a record. Use a borrowed suffix per nested frame and finish it before
  the parent resumes. The ideal call would borrow a scoped callback
  with the same synchronous edit restrictions. This is a known limit
  (WORKAROUNDS 15–17). No compiler change required for this trial.

- Taking a shorter live bitmap with `live.as_mut_slice().take(rows+1)`
  lost mutability. I passed the whole array and bounded indices by
  `ends.len-1`. A mutable prefix loan would express that limit locally.
  The compiler messages are in session/oracle/failures/path-loan.txt.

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

- cache.rs needs syntax and Forma parser completions, source span remap,
  and a lease store for foreign ASTs and summaries. The adapter retains
  Arc values and the single live traversal's backing. K owns the
  interned path bytes, ID reuse, hashes, UTF-8 admission and placement.
- cx.rs needs the workspace and imports join for filesystem request
  completions, ActivePolicy and the map currently read and mutated
  directly in sources and edits. Rust still executes OS operations and
  lends a BTreeMap to those callers.
- retained.rs needs value equality for cleared files, string tables,
  expanded programs and the debug projection of Types, plus lower's
  design scans and captures. The adapter supplies those comparisons.
- session.rs needs the driver, analysis, graph, symbols, edits, preflight
  and Forma consumers. The callback requests can be tested locally.
  Their joins are out of this group's ownership. The Rust staging layer
  still drives those calls and owns external payloads and temporary maps.
- The integration branch at 4a1d896ec still has only coverage.csv in
  driver, graph and analysis. No shared schema change is needed for this
  stage. See session/NOTES.md for the continuation protocol.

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
