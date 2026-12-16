# Bake

## Friction

In bake_lint.rs the zero-decimal writer multiplies a decimal significand
by two, appending a carry per round. Writing `for i in 0..<n:` before
a conditional increment of n led to `Lean certify gate failed on bake
(525 residual site(s)): cli_lint_digits (function 90) failed Lean cutpoint
check`. `laser verify --lean` identified four loops. Saving `let end=n`
and using `for i in 0..<end:` passed with no semantic change. I would
prefer the original counted loop and a diagnostic naming the modified
bound. No compiler modification requested.

To pass text scratch to ks_pt_measure I tried
`var data: Arena[f32]=arena_new(0)` and
`cli_do(edit a: data.as_mut_slice())` with `edit a: Slice[f32]`.
The [small caller](repro/arena/caller.lsrk) failed.

```text
check caller.lsrk: FAILED (0.40 ms, 1 diags, 0/0 checks deleted)
  [LSR0107] Error line 8:2 (176..221): unknown Arena method `as_mut_slice`
```

I used typed scratch loans at the ABI.
An editable slice of an initialized local arena would let the K caller
allocate that scratch itself.

The projection loan can select either the staged or previous table.
I tried `var source=table.take(size)` followed by `source=extra`.
LSR1013 requires an immutable slice binding. I used scalar start and
limit offsets over one loan. A conditional expression selecting an
immutable subslice of the same loan would simplify this code.

Keeping the count and frame output loops in cli_bake_projection
also produced the following diagnostic twice.

```text
Lean certify gate failed on `bake` (889 residual site(s)): cli_bake_projection (function 150) failed Lean cutpoint check
```

Moving the output loops to cli_projection_write passed. I would like
to keep the loops in place and see the failing loop and proof condition.
The seven imported interfaces compile with no changes to their records.

I also tried replacing the wire import in a named fault test while
the shared modules imported the original. This produced LSR0203 for
duplicate native exports. Removing the export markers still left
colliding public names. I now stage one module graph per changed
dependency. I would like to redirect a whole graph's dependency in
a test without rebuilding the sibling paths.

## Remaining dependencies on 3214567e

[The provider probe](repro/check.py) reads the driver, theme, computed
style and solver interfaces. It tests the remaining missing root font
setter only after looking for a definition in the kernel tree.

| File | Work that still depends on Rust | Retained lines |
|---|---|---:|
| bake/mod.rs | Typed Steps, VM traps, Values and provider replies. Set the root font on the published tree in project, lines 901–918. | 802 of 1,421 |
| bake/layout.rs | Lower remaining BoxStyle fields, register display solvers and run LayoutJob from the SimpleTree starting at line 543. | 462 of 631 |
| bake/tree.rs | Evaluate bindings and install the plan theme in typed setters during emission, lines 279–380. | 208 of 419 |
| tests/it/refreshes.rs | Compile the source and execute overlay, reply and replacement histories through core_runner, including lines 157 and 263–270. | 368 of 368 |
| tests/it/midi.rs | Produce checked plans and warnings from source and paths, parse steps and run filesystem grant cases at lines 17–202. | 219 of 219 |
| tests/it/baked_release.rs | Produce the plan and run adoption and release history, lines 116, 172 and 201. | 208 of 208 |

Retained lines are original file sizes minus deleted lines in
`git diff --no-index --numstat` against the installed copy. They
include comments, imports and tests. The original tests stay intact.

### Session and evaluator

K owns the memo value pool, resource columns, catalog, settings, fact
request order, derive table, live scope, graph application and
publication. The plan loans and data dispatch interfaces do not yet
execute Steps against BakeScope or carry a DataSource reply through
the same mutable Store. The Rust host retains actual Values and trap
details. Relative style resolution also needs the document font
update, cache invalidation and recalculation done by the typed tree.

The [root font caller](repro/mod.lsrk) still fails on this compiler.

```text
check mod.lsrk: FAILED (0.28 ms, 1 diags, 0/0 checks deleted)
  [LSR0102] Error line 3:2 (121..175): unknown K function `ks_style_tree_set_root_font_size`
    hint: Declare the function or import it from its defining module.
```

### Layout

K now selects both inherited style rows using the kernel's computed
style module. The adapter exposes the private provider inputs with
read-only accessors in the scratch copy. The Rust solver registry
still supplies block, flex and grid jobs. The shared layout API needs
a LaSolverReply and continuation for each display turn. The registered
Rust LayoutJob exposes final layout and shaping batches. The missing
link is a producer taking the lowered tree, constraints and callbacks
through those turns. The public frame map remains a Rust API boundary.

### Tree emission

The style kernel's ks_theme_bind and ks_theme_restore maintain a
per-emitter table ID. The property setters used by emit_node resolve
colour and dimension names through the current thread's typed
Arc of theme entries. They need a consumer of that K context and
a lease on the underlying entries through both success and failure.
The adapter still binds the Rust table. It also executes bindings,
lends typed property and patch values and materializes the StyleTree.

### Test producers

cli_compile and cli_compile_path_all_warned now start CliCompileCall
requests. They need generation-matched parser, analysis, lowering and
plan replies, including phase 13 and warning rows. cli_tests selects
and orders supplied step rows. The MIDI cases need a syntax producer
for those rows. The other two modules require the live histories in
tests/support/core_runner.rs, assigned to runtime_cases. Exercising
individual plan and bake operations cannot establish whole-test replay.

## Integrated gate

Stock and adapted contract each passed 2,275 tests, failed the same
116 and ignored four. The 10 ms Forma budget at
tests/it/forma_rows_check.rs line 478 failed in both runs. The breaking
write took 11.288848 ms stock and 10.873554 ms adapted. The dependent
exact-agent-mcp passed all 19 tests both times.

Both runs reproduce the same six scoped failures. The release test at
line 134 retains the replaced record. In refreshes.rs the overlay shows
0 instead of 1 at line 194, the request repeats at 215, forced replacement
fails at 242 and 310, and line 291 reports ReplyRefused. The normalized
panic messages agree. [Evidence](evidence.json) retains the failing
status, test names and scoped panic output. Rung 3 remains blocked.
