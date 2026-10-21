# Lane 4 report

[observed] Implemented only `crates/laser-cli/`, `tests/conformance/`,
`examples/`, and this report. No shared crate API, dependency, repository script,
LLP, or other lane's source was changed. Rust remains edition 2024 with zero
external crates. Workload sources and acceptance fixtures are independent,
unverified oracles; this report does not claim the v0 language slice passes.

## What works

[observed] The CLI dispatches all requested commands, emits JSON objects per
line with revisions, and supports `--human`. It recursively reads sorted source
packages, hashes sorted path/text pairs, accumulates parse/check diagnostics,
preserves phase order, renders source/caret context, prints check summaries,
and uses exits 0/1/2. `run` calls the existing `run_main` and preserves Pilot's
ordered trace before its final run record. Enforcement tables become records.

[observed] `query symbols` traverses AST declarations and methods without sema.
Type lookup uses source-node spans and `Tables.types`; effects come from
`Tables.fn_sigs`, with declared/inferred origins and explicit unknowns. Unit
tests exercise known signatures beside an invalid neighbor using synthetic AST
and tables; no fake checker facts are produced by the executable.

[observed] Formatting uses the existing parser/printer, assigns missing IDs,
preserves existing IDs, and detects drift under `--check`. Assignment invariants
are unit tested. Source roundtrip and actual formatter execution await lane 1.

[observed] All 64 requested `why` pages are embedded, under 60 lines, and tested
through the executable. The table/file correspondence is checked both ways.

[observed] The conformance runner validates headers, checks repeated errors as
a multiset and optional positions, compares normalized ordered JSON records,
and reports every execution failure together. Only revision/timing fields are
erased; object key order is ignored. Determinism fixtures additionally replay
and compare raw output. A unique-temp-directory test executes a synthetic
binary over one passing and two failing fixtures. Another test proves the
real/no-op unit-returning mutator observations differ.

[observed] Inventory: **59 fixtures, 18 areas, 25 check / 21 run / 13 test**.
All 59 are explicitly unverified. The conformance test reports **0 language
fixtures passed, 59 unverified, 0 failed**. The Rust harness tests pass.
The subscription example contains 7 positive test blocks and 10 negative
fixtures. The conditional key encoder has signed-i64/UTF-8 encoding, decoding,
and 4 test blocks with hand-written bytes, order, prefix, and malformed cases.

## Commands and evidence

[observed] These commands completed successfully on Node v26.11.1,
Python 3.9.6, and stable rustc 1.99.1:

```sh
cargo fmt --package laser-cli
cargo build --workspace
cargo test -p laser-cli
cargo test -p laser-cli --test conformance conformance_corpus -- --nocapture
npm run check
GIT_INDEX_FILE="$PWD/.lane/handoff.git/index" node scripts/caps.mjs
```

[observed] `cargo test -p laser-cli`: **18 tests passed**, none ignored or failed.
`npm run check`: caps regression tests **22/22**, issue validation and LLP
reference/metadata validation passed. Ordinary caps sees the shared index;
the extra caps invocation sees all new files staged in the local handoff
index (**315 source files scanned**). Tests' throwaway repositories run without
that index environment, so their staging remains isolated.

[observed] `target/debug/laser --version`, `--help`, `why E_REGION_ESCAPE`, and
`--list-fixtures` work. Unknown commands/codes exit 2. Checking the two positive
subscription files emits two `E_UNSUPPORTED` diagnostics and one summary,
exit 1, because the parser remains a lane stub. The human path prints both
location and caret. This failure is explicit, not a successful language check.

## Missing and stubbed

[observed] `parse_file`, `print_file`, `check_package`, and `run_main` remain
other lanes' `todo!()` entry points. All four calls are wired with their
unchanged public signatures. A local `LANE-STUB` adapter catches only the
known `not yet implemented: lane ...` panic; other panics resume unwinding.
The binary's panic hook suppresses only that known stub panic's stderr noise.
Remove this adapter/filter after lanes 1–3 land.

[observed] Pilot exposes neither a test nor session entry point here.
`test_stub` emits per-discovered-test `incomplete` records (or `<tests>` when
compilation/filtering yields none) and exits 1. `session_stub` answers every
JSON request, preserves request IDs, and reports unsupported enforcement with
`status: not_implemented`; malformed requests/unknown operations exit 2.
These are labelled `LANE-STUB` and must be replaced with lane 3's real APIs.

[observed] Every runtime fixture has a sibling JSONL file, but most contain
terminal expectations only. They are **unfinished trace goldens**, not verified
full stdout. Complete them against the concrete event schema, preserving the
independent assertions and expected observations, before removing unverified
status. The runner compares every field/event and does not silently project
these omissions away. No runtime golden was copied from a stub's output.

[observed] Retention and damaged-domain scripts are written alongside fixtures
and under the subscription example. The `.lsr` runner does not execute these
separate session scripts. Concrete session responses and retention selectors
are unavailable. Orphan-cycle detection, restart/refused reentry, host
retirement, example execution, and warm language-performance budgets are
therefore unverified. The `why` snippets are illustrative source oracles too.

## Decisions and integration notes

[inferred] The brief/spec leave these implementation details open:

- Revision parts alternate UTF-8 path and text bytes in lexical path order.
  Paths retain their supplied spelling; usage/help/version/why and the session
  stub use the empty-input revision. Symbolic links in package walks are refused
  with usage exit 2 to keep traversal finite. Empty packages are usage errors.
- Parse diagnostics sort within the parse phase; sema diagnostics sort within
  the check phase. Source IDs follow sorted paths. Runtime diagnostics follow
  the trace produced by the evaluator; its final run status follows them.
- Missing IDs are deterministic 96-bit SHA-256 prefixes of path, declaration
  namespace/name, and ordinal. Existing attributes always survive subsequent
  edits. Imports and nested declarations receive identities too. The formatter
  does not run sema or alter inferred contracts. File write failures accumulate.
- Program stdout is rendered directly only in human mode. JSON mode uses the
  Pilot trace for console observations, preserving the JSON-lines contract.
  Lane 3 must include console output in its trace instead of relying solely
  on `RunReport.stdout`.
- Each subscription registration owns a polling task and a task-local cleanup
  resource. Shared watch sequence/generation checks deduplicate updates.
  Delivery snapshots listener handles, checks each open flag, and copies the
  callback before invocation. Detach clears captures and removes an empty watch
  by identity, so an older task cannot remove a replacement watch.
- The message decoder requires a final newline, nonnegative i53 sequence, and
  nonempty UTF-8 row keys. Retained rows leave scratch storage via `promote`.
  `Net.respond` is FIFO/queues future responses; a direct `apply_update` test
  checks a stale generation even with a higher sequence. True out-of-order
  host completions need the session fake. A response queued after cancellation
  is not proof of retirement; require `retire` in the finished trace oracle.
- A normal orphan-cycle program returns successfully; its negative outcome
  belongs to the session census. No invented census diagnostic was added.
  A no-op mutator also returns normally, but its post-state trace differs from
  the real mutator's. The seeded reverse-order listener fails its assertion.
- Session scripts assume root `last` and a whole-heap census when root is
  omitted. These are explicitly unverified selector/schema proposals for lane 3,
  not implemented API claims. Reject truncated reports as absence-of-retention
  evidence. See the paired `.session.md` files for required outcomes.
- A directory includes every `.lsr`, including deliberate negatives. Run
  subscription positives from a temporary package containing just its manifest,
  client, and tests; `check` can take both positive files explicitly. No package
  exclusion configuration was invented. The key encoder remains conditional.

[observed] One shared-interface gap remains: `File` contains `FileId` but no
path/module, and `check_package` receives no source map. The CLI preserves
source paths/revisions, but cannot convey directory-relative module paths to
sema through the existing API. Coordinate that addition before expecting
multi-directory import resolution. No shared API shape was changed here.
Function-value clone support, view `len`, constant object roots, and resource
cleanup behavior also require checker/Pilot acceptance; the example READMEs
identify these assumptions. Do not widen contracts just to accept the oracles.

## Diagnostic codes

[observed] The CLI itself constructs only **E_UNSUPPORTED** (unavailable lane
phase) and **E_UNSUPPORTED_TARGET**. It forwards parse/sema/Pilot diagnostics
without renaming their codes. **No new diagnostic code was introduced.**
Usage failures use `kind:error`; missing session implementation uses
`kind:enforcement`, and missing test execution uses `kind:test`/`incomplete`.

[observed] The embedded table covers every code requested by the brief:

```text
E_UNEXPECTED_TOKEN E_UNEXPECTED_EOF E_UNEXPECTED_CHARACTER
E_UNTERMINATED_STRING E_BAD_ESCAPE E_LONE_SURROGATE E_BAD_LITERAL
E_PROFILE_NOT_FIRST E_IDENTITY_DUPLICATE
E_UNRESOLVED_NAME E_PRIVATE_ITEM E_DUPLICATE_DEFINITION E_SHADOW_SAME_BLOCK
E_UNSUPPORTED E_INTRINSIC_OUTSIDE_PRELUDE
E_TYPE_MISMATCH E_NONEXHAUSTIVE_MATCH E_MISSING_BOUND E_IMPLICIT_CONVERSION
E_ARITY E_UNKNOWN_FIELD E_MISSING_FIELD E_NOT_CALLABLE E_NO_METHOD
E_ASSIGN_IMMUTABLE E_CANNOT_INFER E_INVALID_TRY E_AWAIT_OUTSIDE_ASYNC
E_BREAK_OUTSIDE_LOOP E_ANNOTATION_DISAGREES
E_EFFECT_NOT_DECLARED E_AMBIENT_AUTHORITY E_CAPABILITY_NOT_PROVIDED
E_FORGED_CAPABILITY E_REGION_ESCAPE E_VIEW_STORED E_VIEW_ACROSS_AWAIT
E_CLOSURE_CAPTURES_VIEW E_INOUT_OVERLAP E_ACCESS_CONFLICT E_RESOURCE_UNCLOSED
E_RESOURCE_IN_REGION E_OBJECT_IN_FROZEN E_USE_AFTER_MOVE E_MOVE_OUT_OF_PLACE
E_OVERFLOW E_DIVIDE_BY_ZERO E_INDEX_OUT_OF_RANGE E_KEY_NOT_FOUND
E_ITER_INVALIDATED E_STACK_OVERFLOW E_ASSERT_FAILED E_UNREACHABLE
E_UNWRAP_NONE E_UNWRAP_ERR E_HOLE_REACHED E_CONVERSION_FAILED
E_REFINEMENT_FAILED E_DOMAIN_INVALIDATED E_PROFILE_REQUIREMENT
E_UNSUPPORTED_TARGET E_TEST_NONDET_UNDECLARED
W_CONTRACT_ASSERTED_NOT_PROVED N_INCOMPLETE
```

## Commit handoff

[observed] The shared worktree index/ref lives outside this writable worktree:
`/Users/ccheever/projects/laser/.git/worktrees/lane4/index.lock` could not be
created (`Operation not permitted`). The shared branch and index were untouched.
To honor the commit request within the permitted filesystem, commits live in
`.lane/handoff.git`, which reads existing parent objects through an alternate;
all new Git objects and refs are inside this worktree. The final incremental
bundle is `.lane/lane4.bundle`, based on `650d882`. It contains the implementation
commit and final report/fixes commit. The bundle itself is not tracked.

[observed] Integrate from a clean integration worktree, rather than cherry-pick
over the unchanged shared index and these already-present working files:

```sh
git fetch /Users/ccheever/projects/laser-lanes/lane4/.lane/lane4.bundle refs/heads/lane4-handoff
git cherry-pick 650d882..FETCH_HEAD
```

[observed] `git bundle verify .lane/lane4.bundle` checks the handoff against
its prerequisite. The ordinary lane branch still points at the initial commit;
its ref cannot be updated by this sandbox. Use the bundle or local handoff ref
as the final committed result.
