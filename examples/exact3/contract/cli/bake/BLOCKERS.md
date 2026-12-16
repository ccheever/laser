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

Each row names the first missing capability on a path required for
completion. The kernel and CLI interface documents reserve these
names. There is no matching K function in the merged provider trees.
The [probe](repro/check.py) checks for definitions before invoking
`laser check` on each minimal caller. The arguments stand for row IDs,
pending an actual provider signature. These are missing dependencies,
so compiler support for shared records alone does not resolve them.

| File | Capability and direct use | Rust lines retained in the adapted checkout |
|---|---|---:|
| bake/mod.rs | [Install the root font size for relative style resolution](repro/mod.lsrk) in project, lines 901–918 | 802 of 1,421 |
| bake/layout.rs | [Resolve an inherited property](repro/layout.lsrk) for direction and font size, lines 210 and 374 | 472 of 631 |
| bake/tree.rs | [Bind and restore a theme](repro/tree.lsrk) across recursive emission, lines 279–380 | 208 of 419 |
| tests/it/refreshes.rs | [Compile a source into a plan](repro/compile.lsrk) before runner boot or diagnostics, lines 157, 263–270 and 341 | 368 of 368 |
| tests/it/midi.rs | [Compile MIDI commands and events](repro/compile.lsrk) in the driver, including lines 17, 26, 44 and 54–57 | 219 of 219 |
| tests/it/baked_release.rs | [Compile a source into a plan](repro/compile.lsrk) before bake and adoption, lines 116, 172 and 201 | 208 of 208 |

The source counts subtract deleted original lines reported by
`git diff --no-index --numstat` between each pinned source and the
adapted scratch copy. They include imports, comments and tests. The
middle column identifies the directly blocked spans. Other retained
lines include independent work such as value evaluation and layout
job submission. All test files must remain unchanged. The counts
there measure the files awaiting end-to-end K replay.

### Remaining Rust ownership

* **mod.rs** still runs the bytecode interpreter and lends the actual
  Value objects to VM and resource calls. The adapter converts cached
  Values to and from the trusted VM encoding. K owns their payload pool,
  resource columns, compact catalog, settings, fact request order,
  derive table, live scope, graph application and publication. Rust calls
  DataSource and Store. It also materializes the typed StyleTree through
  apply and sets its rem basis. The failed projection retains the old
  roots, sites, frames and journal.
* **layout.rs** still obtains direction and font size by walking style
  ancestry, lowers the remaining style fields and drives LayoutJob.
  K now measures text using ks_pt_measure, resolves key generations
  and computes and retains absolute frames in the shared K table.
  A font size read from only the current node would miss inheritance.
* **tree.rs** now uses shared view allocation, sites, roots and frame
  bindings along with the K child, list and slot index. Rust supplies
  expression values, typed scope payloads, journals and property or
  patch loans. K owns the operation arena and its checked prefix.
  Theme binding in emit_node changes the environment seen by setters.
  Storing a tuple alone cannot install that environment.
* **midi.rs** also needs [path compilation with warnings](repro/compile_path.lsrk)
  for lines 94–202 and the [test step parser](repro/parse_steps.lsrk)
  for lines 61–93. The projection group's cli_tests_json requires a
  typed list from that parser. Rust owns the test fixtures' filesystem
  calls and compiles source strings. K validates the sent shapes.
* **refreshes.rs** and **baked_release.rs** also require the runner in
  tests/support/core_runner.rs, assigned to runtime_cases, for overlay,
  reply, adoption and release histories. Their original assertions
  fail at the Rust pin before K is installed.

### Minimal caller output

```text
check layout.lsrk: FAILED (0.31 ms, 1 diags, 0/0 checks deleted)
  [LSR0102] Error line 3:2 (122..175): unknown K function `ks_style_node_ref_computed_row`
    hint: Declare the function or import it from its defining module.
check mod.lsrk: FAILED (0.27 ms, 1 diags, 0/0 checks deleted)
  [LSR0102] Error line 3:2 (121..175): unknown K function `ks_style_tree_set_root_font_size`
    hint: Declare the function or import it from its defining module.
check tree.lsrk: FAILED (0.25 ms, 1 diags, 0/0 checks deleted)
  [LSR0102] Error line 3:2 (114..149): unknown K function `ks_style_theme_bind`
    hint: Declare the function or import it from its defining module.
check compile.lsrk: FAILED (0.30 ms, 1 diags, 0/0 checks deleted)
  [LSR0102] Error line 4:2 (187..213): unknown K function `cli_compile`
    hint: Declare the function or import it from its defining module.
check compile_path.lsrk: FAILED (0.29 ms, 1 diags, 0/0 checks deleted)
  [LSR0102] Error line 3:2 (117..164): unknown K function `cli_compile_path_all_warned`
    hint: Declare the function or import it from its defining module.
check parse_steps.lsrk: FAILED (0.32 ms, 1 diags, 0/0 checks deleted)
  [LSR0102] Error line 3:2 (126..150): unknown K function `cli_tests`
    hint: Declare the function or import it from its defining module.
```

## Integrated gate

Stock and adapted contract each passed 2,275 tests, failed the same
116 and ignored four. The 10 ms Forma budget at
tests/it/forma_rows_check.rs line 478 failed in both runs. The breaking
write took 11.990540 ms stock and 12.154238 ms adapted. The dependent
exact-agent-mcp passed all 19 tests both times.

Both runs reproduce the same six scoped failures. The release test at
line 134 retains the replaced record. In refreshes.rs the overlay shows
0 instead of 1 at line 194, the request repeats at 215, forced replacement
fails at 242 and 310, and line 291 reports ReplyRefused. The normalized
panic messages agree. [Evidence](evidence.json) retains the failing
status, test names and scoped panic output. Rung 3 remains blocked.
