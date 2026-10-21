# i3-merge report — 2026-10-21

[observed] Merged `iter2` (`7395a28`) into this lane's starting third-iteration
revision (`0003637`). Merge commit: `5217c47`. Both parents are preserved.
Work stayed inside this worktree on `i3-merge`; no other branch was changed,
and no agents, stashes, pushes, clones, or other machines were used.

[observed] Read `.lane/common.md` and `.lane/brief.md` in order. The requested
`.lane/addendum-pass2.md` was absent. Applied the repository's `llp-orient`
and `style` guidance, the composition RFC and its panel dispositions, the
P26–P31 implementation scope, the prelude contract, and the prior lane reports.
Foundation is empty and the governing LLPs remain Draft. This merge adds no
language policy, design document, dependency, check, or process apparatus.

## Conflict resolutions

| Conflicted file | Resolution |
|---|---|
| `crates/laser-core/src/divergence.rs` | Retained iter2's published D030 for Rust record updates. Moved the four composition entries to D031–D034, retaining ledger version 2 and the composition-aware D011–D014 descriptions. Core completeness checks now require 34 unique consecutive IDs. |
| `crates/laser-syntax/src/printer.rs` | Used iter2's explicit `Printer { source }` context and `print_file_with_source`, then reapplied every printer addition from `4ffcde4..9ed65e3`: `read`, function parameter modes, function-type authority bounds and grouping, `@name`/`@self`, and projection/patch declarations. Both printer/parser test sets pass. |
| `crates/laser-cli/src/query_support.rs` | Kept canonical standalone-file loading, Laser-manifest detection, package boundaries, record-update traversal, and checked-type substitution from iter2, together with iter3's shared `identity`, `load_subject`, and `select` helpers for context/interface/expand queries. |
| `crates/laser-cli/src/args.rs` | Union of the help text, including `check --stub-bodies`, interface/expand queries, human run diagnostics and explicit `--json`. Both global presentation flags remain filtered before command parsing. |
| `crates/laser-cli/tests/iteration2.rs` | Retained the exact union of both parents' 24 tests, verified by comparing test-function names. Updated the ledger count to 34. The synthetic multi-file stubbing test now declares a Laser package; its diagnostic assertions are unchanged. Added interface queries to the relative/absolute standalone-file regression. |

## Divergence renumbering

| Origin | Previous ID | Integrated ID | Meaning |
|---|---|---|---|
| iter2, already published | D030 | D030 | `Name { field: value, ..base }` → `{ ..base, field: value }` |
| iter3 syntax | D030 | D031 | Generated projection and `From` conversion |
| iter3 syntax | D031 | D032 | Single-origin view result `[]u8 @p` |
| iter3 syntax | D032 | D033 | Eligible trait adapter `Trait.of(x)` |
| iter3 syntax | D033 | D034 | Read-only parameter mode |

[observed] Audited tracked references to D030–D034. The parser emission site
and its two regression references still correctly name D030 for Rust record
updates. Composition entries have no separate parser emission sites, why-page
IDs, or fixtures needing renumbering. Updated the core and CLI ledger counts.
Ignored `.lane/` reports remain historical records of their original deliveries;
the map above supersedes their provisional composition IDs.

## Integration fixes and evidence

[observed] The first workspace run exposed two failures beyond the permitted
prelude failures: the merged argument parser had lost `--json` filtering, and
the external-body stubbing test had relied on implicitly loading siblings.
Restored filtering and added the test's explicit `{"laser":{}}` manifest,
preserving standalone-file behavior and the original stubbing assertions.

[observed] Combining iter3's redundant-read rewrite with iter2's source-aware
printer exposed a separate span mismatch: removing `read ` reparses shorter
text, while printing against the original text can drop an authored binary
continuation. Reproduced with a synthetic `W_READ_REDUNDANT` rewrite on
`fn f(read x: i53) -> i53 { x + 12345 +\n  1 }`. The regression failed before
the fix. `format_read::apply` now returns each rewritten source alongside its
AST; both ordinary formatting and package materialization pass that matching
source to the printer. Original input text remains available for change
detection and fixture-header preservation. The regression now passes.

[observed] Automatic merges preserve the reviewed iter2 fixes for callback
origins, resource obligations, postconditions, totality, record-update borrowing,
Schema dispatch, JSON work bounds, session fakes, query facts, run output, and
syntax recovery. Their existing tests pass. All conformance and subscription
fixture integration tests pass; this lane did not re-record goldens.

## Verification

[observed] Ran these commands against the merged implementation:

```sh
cargo fmt --all
cargo fmt --all -- --check
cargo build --workspace
cargo test --workspace --no-fail-fast
npm run check
git diff --check
```

[observed] Build, formatting, whitespace checks, and `npm run check` pass.
The repository check passes budgets, all 22 caps regressions, issue format,
and LLP validation with zero errors or unchecked references. All Rust source
files remain below 1,500 lines and no external crates were added.

[observed] Workspace tests: **459 passed, 3 failed, 1 ignored**. The ignored
test is the existing manual performance measurement. The only failures are
the three explicitly permitted by the brief:

- `laser-sema`: `builtin_intrinsics_mirror_contract_without_parser`
- `laser-sema`: `parsed_prelude_agrees_in_names_arity_modes_effects`
- `laser-pilot`: `every_prelude_intrinsic_has_a_dispatch_path`

[observed] These failures reflect the new composition prelude APIs awaiting
their checker/runtime implementations. CLI: 101 passed; syntax: 81 passed;
core: 7 passed. All 24 CLI iteration tests pass, including both parents'
formatter, divergence, query, run-output, and body-stubbing coverage.
The complete workspace log is `.lane/merge-workspace-tests.log`; gate output
is `.lane/merge-check.log`; the pre-fix continuation reproduction is
`.lane/read-continuation-before.log`. Logs are ignored local evidence.

## Shared interfaces and diagnostics

[observed] Shared interfaces relative to the starting third-iteration revision:

- `laser-core`: ledger content/count changes above; no diagnostic data-shape
  changes or new error/warning codes.
- `laser-syntax`: preserves iter3's AST unchanged and imports iter2's public
  `print_file_with_source(file, source)`. Source-free `print_file` remains.
- `ast.rs`, `tables.rs`, and semantic `types.rs`: no merge-resolution changes.
- `std/prelude.lsr`: imports iter2's `Limits.max_work: size` while retaining
  all third-iteration declarations/signatures. The builtin/default/runtime
  work-budget implementation and updated explicit Limits literals come with
  the merge. Downstream explicit Limits literals must supply `max_work`.
- Pilot's iter2 session additions are retained: `Completion::LoseAcknowledgement`,
  `Completion::Resolve { committed }`, `FakeState { random_seed, env, fs }`,
  `Session::install_fake_state`, and `Session::fake_state`. Exhaustive downstream
  Completion matches must handle those variants.
- `format_read::apply` has an internal CLI return value containing rewritten
  sources. This changes no crate-public API or diagnostic contract.

[observed] This merge introduces no diagnostic producer and no E_/W_/N_ code.
The inherited Rust-update parser emits existing `E_UNEXPECTED_TOKEN` with
divergence D030. The formatter consumes `W_READ_REDUNDANT` proposals; it does
not emit that warning. Existing diagnostic inventories and forwarding behavior
remain as recorded in the source lane reports. The third-iteration why pages
for `E_READ_WRITE`, `E_READ_ESCAPE`, `W_READ_REDUNDANT`, `E_VIEW_ORIGIN`,
`E_CAPTURE_AUTHORITY`, `E_AMBIGUOUS_FROM`, and `E_OBJECT_ACROSS_INSTANCE` remain.

## Remaining work and handoff

[observed] No assigned merge work is stubbed or missing. Existing third-iteration
checker/runtime work remains with those lanes, including the three prelude
failures. Existing CLI adapters for generated expansion, authoritative interface
facets/footprints/purity, redundant-read warning production, and child instance
traces remain pending their producers; this merge does not claim those features
are complete. No new `LANE-STUB` was added.

[inferred] No RFC/P26–P31 gap required a new language decision. Implementation
choices were limited to an explicit manifest for a multi-file test and keeping
rewritten source text paired with the AST whose offsets it defines.

[observed] Integrate this lane by merging its branch so the two-parent merge
history survives. Preserve the D030/D031–D034 map and `Limits.max_work`, and
resolve future printer changes within the source-aware context. The final
follow-up commit contains this report. No permission or external action is
needed to use the completed local commits.
