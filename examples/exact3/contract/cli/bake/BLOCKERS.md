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

## Missing kernel operations

The [kernel interface](../../../kernel/style/README.md) names the
operations below. Its shared schema supplies records, including
KsStyleOp, KsStyleTree, KsThemeScope and KsMonospace. None of the
three functions has a definition in the merged kernel K files.
Run `python3 repro/check.py` from the bake directory. It checks the
interface and declarations first, then checks each minimal K caller
in isolation. Arguments represent row IDs for the probe. The public
signatures are still to be determined. These are dependency gaps.
The compiler correctly reports an unresolved call.

| Rust file | Immediately affected block | Lines outside the adapter's replacement spans |
|---|---|---:|
| bake/mod.rs | project, 901–918, 18/1,421 (1.3%) | 1,111/1,421 (78.2%) |
| bake/tree.rs | emit_node, 279–380, 102/419 (24.3%) | 260/419 (62.1%) |
| bake/layout.rs | text measurement before sizing, 52–58, 7/631 (1.1%) | 519/631 (82.3%) |

The last column counts original physical lines still in the copy,
including imports, comments and tests. It measures the remaining
Rust surface, not effort or the share due to one missing operation.
The replaced ranges in [install.py](oracle/adapter/install.py) are
59–149, 185–199 and 204–209 in layout and 36–100, 179–188,
217–278 and 398–419 in tree. In mod they
are 232–250, 334–396, 401–455, 562–584, twelve settlement flag writes,
839–859, 998–1010 and 1100–1203. Replacement spans include glue.

* **mod.rs** needs atomic style tree application with kernel errors.
  Rust calls `tree.apply(&builder.ops).map_err(BakeRunError::Kernel)?`
  at line 910 before publishing roots, sites and journal. Without
  this operation boot and refresh cannot publish a K session. K now
  supplies scheduling, scope lookups and resource reads. Evaluation,
  data completions, live value stores and refresh still run in Rust.
  [Minimal caller](repro/mod.lsrk).
* **tree.rs** needs a scoped theme binding with restoration across
  recursive child emission. Rust calls `style::theme::bind` at line
  309. A tuple value alone cannot install the table for the setters.
  K now supplies arm and frame choices, component fill lookup, the list cap and indexes.
  Rust evaluates expressions, materializes frames and emits typed
  style and property operations through the kernel helpers.
  [Minimal caller](repro/tree.lsrk).
* **layout.rs** needs a text measurement provider for a paragraph and
  runs at each axis offer. Rust calls `mono.measure` at lines 55,
  56 and 58. K selects leaf sizing and canvas defaults, computes metrics and
  lowers dimensions once the
  measurements and kernel bases are available. Rust still supplies
  those inputs, lowers the other styles, runs LayoutJob and walks
  fragments. [Minimal caller](repro/layout.lsrk).

Compiler diagnostics on 91ed8193 follow in file order.

```text
check layout.lsrk: FAILED (0.29 ms, 1 diags, 0/0 checks deleted)
  [LSR0102] Error line 3:2 (117..168): unknown K function `ks_monospace_measure`
    hint: Declare the function or import it from its defining module.
check mod.lsrk: FAILED (0.27 ms, 1 diags, 0/0 checks deleted)
  [LSR0102] Error line 3:2 (119..156): unknown K function `ks_style_tree_apply`
    hint: Declare the function or import it from its defining module.
check tree.lsrk: FAILED (0.30 ms, 1 diags, 0/0 checks deleted)
  [LSR0102] Error line 3:2 (114..149): unknown K function `ks_style_theme_bind`
    hint: Declare the function or import it from its defining module.
```

## Incomplete replay

* **tests/it/midi.rs** also exercises command and event compilation,
  grant warnings, driver test-step parsing and JSON. These are separate
  driver, grants and projection responsibilities. The two sent-message
  bake inputs exercise the K validator. All five tests pass with the
  adapter, but the other entry points still run in Rust.
* **tests/it/baked_release.rs** and **tests/it/refreshes.rs** use
  tests/support/core_runner.rs, assigned to runtime_cases, including
  adoption, ownership, overlays and network replies. The shared input
  plans exercise K analyses. The live runner histories do not replay
  fully in K. The stock pin already fails one release and five refresh
  assertions. Changing test support, expectations or other groups
  would cross this lane's assignment.

## Integrated gate

The stock contract suite fails at the pinned revision. The check keeps
the nonzero return, test identities and scoped panic output. The
latest full comparison has 115 stock and 116 adapted failures. In
scope, all six failures match. The additional failure in the adapted
run is the 10 ms CPU budget in forma_rows_check.rs:478 at 12.514296 ms.
The previous stock run failed this test as well. In isolation it
failed 8/10 times on stock and 10/10 with the adapter. See evidence.json
for both full executions and research.md for the isolated runs.
