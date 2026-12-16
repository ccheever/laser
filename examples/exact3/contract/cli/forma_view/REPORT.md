# Forma view handoff

The group is partial. Four source rows remain open. The latest
`./check.sh` wrote [evidence](evidence.json) and passed the stock comparison. Both Cargo runs failed.
The branch is lane/contract-cli-g-forma_view. The lead merge at aa4e82d684
was current at the last fetch. The compiler reported 3214567e, Rust
1.100.1 and Exact3 fa6a2bcc. No changes were pushed.

| Rung | Files | Assigned Rust lines | Status |
|---|---:|---:|---|
| 3 | 0 | 0 | Integrated suite fails |
| 2 | 4 | 1,597 | Partial source modules |
| 1 | 8 | 3,419 | Replayed test files |
| 0 | 0 | 0 | No untouched files |
| Total | 12 | 5,016 | No completed source rows |

The ledger uses newline counts from the assignment. The lead's 5,028
counts the terminal empty segment of each of the twelve files. These
are file weights, not a count of behavior replaced.

## Ownership changes in this pass

| Source | Work moved into K |
|---|---|
| forma_base.rs | Choose indexed reads, follow token ordinals with cycle detection, produce per-tuple base sets and modes and format shadow pixels from bits. |
| forma_packages.rs | Exclude owners already represented by a design, sort owners, choose SVG read paths and write watch entry names. |
| forma_explain.rs | Find the first matching icon and param, dispatch provider outcomes and write the site response or error. |
| forma_answers.rs | Expand internal param names, translate package line numbers, locate the declaring file and default span and write the diagnostic. |

Six test rows moved to replayed. All counts below are cases.
The design and scale columns overlap. K now performs the parsing
and lookup in the real application, using the Forma and style groups'
code. The view column counts cases calling this group's own operations.

| Test file | Previous status | Design | Scale | View | Passed |
|---|---|---:|---:|---:|---:|
| forma_serve_packages.rs | partial | 26 | 26 | 22 | 26 |
| forma_base_shadow.rs | untouched | 10 | 10 | 0 | 10 |
| forma_base_expression.rs | partial | 8 | 11 | 0 | 11 |
| forma_var.rs | untouched | 8 | 8 | 0 | 7 |
| forma_scheme.rs | untouched | 11 | 11 | 0 | 11 |
| forma_base_scale.rs | untouched | 5 | 7 | 0 | 7 |
| forma_serve_explain.rs | replayed | 9 | 9 | 9 | 9 |
| forma_describe_library.rs | replayed | 3 | 3 | 3 | 3 |

## Checks

* Native and wasm32 Lean builds each reported 2,518 approved and 1,526
  residual sites. All nine distinct base files matched snapshot 007.
* All 593 reference vectors and 162 refusals passed on optimized native,
  checked native, Pilot and Node Wasm. The run also passed 23 private
  boundary tests, three injected shadow allocation failures and two
  diagnostic guards covering staging capacity and a failed key copy.
* One million generated filenames matched. Of one million generated
  designs, 407,761 parsed and 592,239 returned the same diagnostics.
  Another 499,968 malformed UTF-8 inputs were rejected. One million
  scale lookups included 200,797 hits. One million diagnostic packets
  matched with a million refusals each for corrupt and short inputs.
  One million generated tuple graphs matched, along with 11 shadow
  bit cases and 12 fixed graph queries. One million package asset
  graphs matched, with 14 recorded read plans. One million icon
  queries each checked lookup and a response or provider failure.
  Each of the six answer adapters matched one million generated cases,
  including the newly relocated diagnostics.
  All 601 bypass and 601 substitution controls covering 34 binding
  entries were rejected. The seeded dash change failed 13 filename checks. On 19 local implementation files,
  kmutate rejected 682 of 736 faults with zero tool timeouts. All 54
  survivors have entries in [the ledger](mutation-survivors.tsv).
* The repository gate passed seven budget categories, 22 caps tests,
  issue format and 2,375 references across 337 LLP documents.
* For 1,080,000 temporary filename checks the five-pair median was
  1.891 ms in K and 2.917 ms in Rust. Both processes peaked at
  2,146,304 bytes. See [research](research.md) for measurement limits.

## Integration failures

The command `cargo test --locked --offline --no-fail-fast -p contract -p exact-agent-mcp -- --test-threads=2`
exited 101 on both builds. Each reported 1,811 passes, 84 failures and
one ignored before accounting for the aborted binary's missing cases.
The dependent accounted for 19 passes on each build. Seven targets
failed. The full names, test commands, failure output excerpts and
per-case calls appear in evidence.json. Detailed output remains under
`$CARGO_TARGET_DIR/forma_view/{stock,adapter}.log` and the corresponding
`-tail.log` files.

| Target | Representative output |
|---|---|
| compile_cost | For apps/notes/app.contract stock used 33890091 instructions and the adapter used 34027593. The cap is 33762858. |
| it | `fatal runtime error: stack overflow, aborting` in stack_depth::deep_whens_fit_a_small_stack |
| llp1248_wave1 | `format_slate failed` for shop/modules/item-entry/module.contract, `[syntax-expected-declaration]` |
| pages | `plain_plans_keep_their_wire_image` failed the equality assertion at pages.rs:317 |
| ported | `the omission records differ` and `the plan bytes differ` |
| preflight | `No such file or directory` at preflight.rs:592 |
| vnext | `unrepresented style` and `implement missing format-7 constructs` |

An earlier run also failed the growth timing check on stock with
`8x composed uses took 10.45x CPU time` against 9.2x. It passed on
both final runs. No threshold or Rust test was changed.

The harness listed the integration binary and ran all 517 unreported
cases separately. The complete 1,928-case accounting for that binary
alone is 1,819 passed, 107 failed, one ignored and one aborted on each
build. This includes results already counted by Cargo. The two failure
sets matched. The abort remains a failure. Both runs also failed
`forma_icons::a_grouped_row_carries_an_svg_only_icon` outside the
assigned test files.

All eight assigned files also ran independently. Exactly 84 of 85
cases passed on each build. The case at forma_var.rs:149 requires
`forma import css`. The diagnostic says `this app has no design`
and explains that the fallback is unused, without the requested hint.
The adapter trace recorded K calls in all 3 library cases, all 9 explain
cases and 22 of 26 package cases. All 34 passed. K parsed designs in 80 cases,
including all four remaining package cases. It resolved scale names in all 85. The trace compared 3,593
parses and 14,132 scale lookups with unmodified Rust. These are
native replays. There is no source credit here for the provider
implementations or for the compiler and export paths around them.

## Remaining work

See [the blocker log](BLOCKERS.md) for each partial file and
[the handoff](NOTES.md) for the provider requests. The library
dependent does not exercise the private server. Stock failures
remain visible even when the comparison passes.
