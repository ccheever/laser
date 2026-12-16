# Outstanding work

## Upstream producers

* The driver directory contains only coverage.csv. The graph, strings and
  type-check callbacks used by symbols_in still run in Rust. Without an
  authored and expanded file lease, K cannot perform the full Resolver
  traversal against the same scopes, effects and rejected occurrences.
  The current graph loan starts after resolution. No K entry reads a path.
* The shared syntax and checked stores hold IDs. The needed producers are
  described in ../LEAD-NOTES.md under Group handoff and ../NEEDS.md under
  File and Checked. Hint origin tracing needs the expanded instance ancestry
  and the handler's lexical shadow stack. Recovery needs parse_source_partial,
  check_declarations and retry against the modified declaration list. Member
  type attachment needs the component scope and checked action parameters.
  Rust still supplies these operations. emit has a K editor printer, but
  the live graph still takes shape discovery and printed body inputs from
  Rust. See NOTES.md for the requested interfaces.
* visible_fields calls compilation and boots a runner. Both remain outside
  this group's ownership. Feeding those sources through the editor exercises
  K projection only. The CLI argument and diagnostic assertions in symbols
  also depend on other producers.

## Stock failures

The initial stock debug test binary terminated in stack_depth with
`fatal runtime error: stack overflow, aborting`. See oracle/unoptimized.log.gz.
The paired full runs use the emit group's Cargo test configuration for the
four compiler packages. Keep the original test assertions intact.

Two failures in the assigned module remain on stock and in the focused adapter
run. At visible_fields.rs:626, a placeholder styling refusal expected by
`a_placeholder_part_colours_a_text_field_and_nothing_else` returned an Ok plan.
At line 46, `rows_on_any_arm_make_the_field_bare_even_when_cleared` failed
to boot with `unrepresented style alternative for style.background_image`.
See the compressed Cargo logs in oracle/. These failures prevent a clean
rung 3, even before accounting for the bodies still executed by Rust.

Both complete Cargo runs returned 101. Each had 116 failures including
those two field failures. No named test changed outcome between runs.
The remaining 114 failures are outside the assigned modules. The complete
failure lists and command lines are in evidence.json. The logs retain
the assertions and diagnostic output.

## Friction

The generated K replay initially used four spaces alongside tab-indented
source. The error was `mixed indentation. Use one tab or two spaces per
level throughout the file`. Emit one tab per level. Keep spaces inside byte
literals escaped so indentation normalization never changes a fixture.

The first generated Rust packet put the count placeholder at word zero.
All ten arm comparisons failed with `pilot: Ok(0)` and both native results
zero. Use editor at word zero, count at word one. The public graph oracle
caught the error before adding the rest of the projections. A shared typed
packet builder would make field order easier to check. This is a harness
issue and needs no language change.

No unresolved compiler rejection. No compiler changes requested.

## Repository checks

The combined npm run check exceeded its 60-second limit on the first
two attempts. Each constituent check passed on its own or during the
first run. See REPORT.md for counts.
