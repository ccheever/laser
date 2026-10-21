# i2-cli report — 2026-10-21

[observed] Implemented in this worktree on `i2-cli`; the initial implementation
commit is `faa301e`. Changes are confined to `crates/laser-cli/` and this report.
No other crate, shared representation, fixture, example, or golden was changed.
No agents, other machines, other branches, pushes, or stashes were used.

[observed] Read `.lane/common.md`, then `.lane/brief.md`.
`.lane/addendum-pass2.md` was absent at both the beginning and final verification;
there was no pass-two addendum to apply. Continued under the two available briefs.

## Governing context

[observed] Used the installed `llp-orient` and `style` instructions. Foundation is
empty; the governing documents remain Draft in current. The implemented subset
and lane authorization govern this work: LLP 0007 architecture and P1–P15;
LLP 0001.018 §2 decisions 2/36, §§3.2/3.6/3.7, §4.3 and §6;
LLP 0001.002 §§3, 8.2–8.8 and the amendments from
`git diff 82c7cb5 29f8a51 -- llp/0001.002-fire-language.spec.md`;
LLP 0001.003 §§1, 2.1, 2.3, 2.5 and 3.1. Read `std/prelude.lsr` without changing
its contract. No design document or process apparatus was added.

## Delivered and verification

[observed] All these commands pass:

```sh
cargo fmt -p laser-cli -- --check
cargo build --workspace
cargo test -p laser-cli
npm run check
```

[observed] Final CLI test result: **72 passed, 0 failed, 1 ignored**. The ignored
test is the existing manual performance measurement. Both conformance suites
pass against the existing goldens; the harness explicitly requests run records
on stderr and validates the new run exit codes. No goldens were regenerated.
The repository gate passed all budget, 22 caps regression, issue, and LLP checks.

[observed] Focused proof commands:

```sh
cargo test -p laser-cli --test iteration2
cargo test -p laser-cli --test cli run_stdout_is_byte_exact_and_records_require_a_separate_stream
cargo test -p laser-cli --test cli run_preserves_trap_incomplete_and_err_with_runtime_diagnostics
cargo test -p laser-cli --test session unavailable_new_fake_apis_refuse_atomically_over_a_live_pipe
./target/debug/laser query storage examples/subscription/client.lsr:observe
./target/debug/laser query access examples/subscription/client.lsr:observe
./target/debug/laser query context examples/subscription/client.lsr:observe
./target/debug/laser query context examples/subscription/client.lsr:observe --budget 700
./target/debug/laser query context examples/subscription/client.lsr:Subscription.close
./target/debug/laser query divergences
./target/debug/laser why E_RESULT_DISCARDED
```

[observed] `laser run` always reserves stdout for the program's bytes, including
Unicode and output without a newline. Diagnostics use stderr, JSON lines by
default and prose with `--human`. Trace, enforcement and terminal run records are
emitted only with `--records <path>`, always as JSON lines even with `--human`.
`/dev/stderr` uses the supplied stderr writer directly, avoiding reopening a
restricted device. Application status is 0/1/101/102 for success/Err/trap/hole;
usage, compilation, missing-main, unsupported-target and stream errors are 2.
A records path that would overwrite program source is refused before truncation.
Other commands retain their existing output behavior.

[observed] `storage` reports function allocations, resolved alloc-row calls,
record/list construction, clone sites, regions, promotions and object
construction, with spans and declared/inferred/checked origins. It labels
measured bytes unknown. `access` reports signature modes (including self),
views/reservations, borrowed/own callbacks, checked closure captures, lent places,
resource locals and cleanup obligations, plus potential OpError/Unresolved
operation owners. Existing semantic tables supply these facts.

[observed] `context` accepts an id from the invocation tree or `file:name`;
qualified method names such as `Subscription.close` work. It returns the
revision, canonical signature/state, signature obligations, effects/uses,
interfaces, up to three ranked package examples with bodies, item diagnostics,
and tests that statically call the item. Replays are byte-identical. Resource
method declarations join their implementation through the checker's resolution,
without requiring a shared-interface change. Hole and invalid-neighbor tests pass.

[observed] `fmt` writes profile-resolved forms on all record declarations.
`fmt --check` detects omitted forms even when identities already exist.
`fmt --package file.lsr` creates `<stem>/package.json` and `<stem>/<stem>.lsr`,
preserves existing ids, assigns missing ids before moving, respects the profile,
and refuses an existing destination. Failed materialization preserves the source
and removes its newly created destination files.

[observed] Four explanation pages were added and embedded: `E_RESULT_DISCARDED`,
`E_INFERENCE_BUDGET`, `E_CONTRACT`, `E_REFINEMENT`, each with failing/fixed source.
`W_CONTRACT_ASSERTED_NOT_PROVED` already had its requested page. The page/source
enumeration tests pass. Human diagnostics inspect the serialized divergence field
without depending on a core field that is absent here.

[observed] Session retention replies expose `unreachable_cycles`. Legacy fake
responses/errors continue to work over live pipes. New fake fields are parsed
and validated atomically, with the unavailable installation reported explicitly;
a live-pipe regression proves a refused replacement leaves the prior script usable.

## Every LANE-STUB and integration action

[observed] These seven markers remain; two predate this lane's changes:

| Location | Behavior here | Integrator action |
|---|---|---|
| `src/format.rs`, `assign_forms` | Small recursive implementation resolves omitted forms from the profile and preserves explicit forms. Fully works in this checkout. | Replace the local adapter with `laser_syntax::assign_forms` after its signature lands. |
| `src/divergences.rs`, `LEDGER` | Empty adapter; `query divergences` reports `items: []`, `status: unknown`, and an explicit missing-ledger reason. Human rendering has the required suffix shape, but a missing entry reports the unavailable Laser form. | Replace with `laser_core::divergence::LEDGER`, map its fields, and remove the query's temporary unknown status/reason. Add a ledger-linked diagnostic assertion once the core field and producer are visible. No divergence ids were invented. |
| `src/commands.rs`, returned error | Pilot's RunReport has no typed returned error. Renders the root value snapshot from its trace to stderr for Err and returns 1. | Prefer Pilot's explicit returned-error value if it adds one. Current snapshots are bounded and may use numeric enum variants rather than source variant names. |
| `src/session_fakes.rs`, fake installation | Pilot only exposes Response/Error completions. Valid nonempty new fake scripts fail together with E_UNSUPPORTED before replacing any state. | Map lost acknowledgement, resolve_as, RNG seed, env and fs seeds to Pilot's actual installation API; replace the temporary refusal test with the requested successful lost-acknowledgement script. |
| `src/session_fakes.rs`, `retention` | Adapts the old report key `orphan_cycles` to `unreachable_cycles`; already-renamed reports pass through. | Remove when Pilot publishes the renamed field. Runtime traces still reflect Pilot's census schema; this adapter covers the session retention reply. |
| `src/session.rs`, `deliver_net` (existing) | Holds unused completions on the CLI side to preserve replacement semantics; forwards one when an operation is pending. | Replace with a true replacement-installation API when Pilot provides one. |
| `src/backend.rs`, panic adapter (existing) | Translates only the old lane todo panic into E_UNSUPPORTED; other panics remain failures. | Remove after integration confirms no upstream lane entry point needs it. |

[observed] The new Pilot capability and obligation types/signatures from the
rewritten prelude do not exist in this checkout's checker/runtime. Consequently
successful new fake execution and a checked OpError/Unresolved sample cannot be
proved here. Query support recognizes these types by checked nominal name when
they land; its owner reports are static potential obligations, not a claim that
it has reconstructed flow-sensitive live obligations. Existing CLI session tests
still use this checkout's `Net.fetch`/`Request.url` API; migrate those inline
programs when the new origin-bound API lands. Existing conformance goldens and
trace-schema changes belong to the corpus lane.

## Decisions where the brief left room

[inferred] These implementation choices remain revisable:

- A context id is resolved under the invocation directory, then only its source
  package is checked. `file:name` checks its nearest package.json ancestor (or
  source parent when there is no manifest). Source discovery skips symlinks,
  hidden directories, target, node_modules, conventional negative fixtures, and
  nested packages. No dependency resolution was added.
- Query storage/access on a file report that file's functions while checking its
  package for resolution. No-match selectors are usage errors. Bodyless resource
  declarations are suppressed when their implementation is present.
- Context examples rank by descending shared parameter-type count, then shared
  effects, then name/source location. Only complete package function bodies
  qualify; at most three are selected. Tests carry `not_run` evidence, or unknown
  when invalid; querying never executes tests or invents cached execution evidence.
- Context sections are admitted in order: obligations, effects, diagnostics,
  tests, interfaces, examples. The JSON record and its newline count as bytes/4,
  rounded up. Omitted entries identify their section/index in a sorted list.
  The identity/signature/state envelope and omitted list are mandatory; if an
  impossibly small budget cannot fit those, `minimum_required_tokens` reports
  that limitation. There are no timestamps or elapsed-time fields in context.
- Fake wire forms prepared for integration are
  `net: [{lose_acknowledgement: true}, {resolve_as: "Committed"}]` (or
  `NotCommitted`), `random: {seed: <nonnegative integer>}`, an `env` string map,
  and `fs: [{path: <string>, data: <string>}]`. The current JSON layer's exact
  integer range applies. Response/error scripts retain their existing shape.
  No acknowledgement loss is simulated as an ordinary network failure.
- `fmt --package` accepts one file and cannot be combined with --check.
  Formatting assigns ids using the original path before materialization;
  subsequent formatting preserves those ids. No dependency closure is created.
- Err rendering uses the existing bounded root trace snapshot because that is
  the only returned-value interface available. Retention-oracle failures keep
  exit 1 as in v0 until Pilot's reclamation amendment removes that old failure.

## Diagnostic and interface inventory

[observed] **No new diagnostic code is emitted by this lane.** New why pages
anticipate codes owned by the checker/Pilot lanes. CLI-owned explicit producers
emit `E_IDENTITY_DUPLICATE`, `E_UNSUPPORTED_TARGET`, `E_UNSUPPORTED`,
`E_UNEXPECTED_TOKEN`, and `E_DOMAIN_INVALID`; run records use `status`, and usage
errors remain existing `kind: error` records without an invented diagnostic code.

[observed] Parser, checker, and Pilot diagnostics/traps are forwarded unchanged,
including their codes and new serialized divergence information when supplied.
The embedded page inventory below covers the codes available to that forwarding
path (not a claim that all new producers have landed):

`E_ACCESS_CONFLICT`, `E_AMBIENT_AUTHORITY`, `E_ANNOTATION_DISAGREES`, `E_ARITY`, `E_ASSERT_FAILED`, `E_ASSIGN_IMMUTABLE`, `E_ASYNC_STALLED`, `E_AWAIT_OUTSIDE_ASYNC`, `E_BAD_ESCAPE`, `E_BAD_LITERAL`, `E_BREAK_OUTSIDE_LOOP`, `E_CANNOT_INFER`, `E_CAPABILITY_NOT_PROVIDED`, `E_CLOSURE_CAPTURES_VIEW`, `E_CONTRACT`, `E_CONVERSION_FAILED`, `E_DIVIDE_BY_ZERO`, `E_DOMAIN_INVALID`, `E_DOMAIN_INVALIDATED`, `E_DUPLICATE_DEFINITION`, `E_EFFECT_NOT_DECLARED`, `E_FORGED_CAPABILITY`, `E_HOLE_REACHED`, `E_IDENTITY_DUPLICATE`, `E_IMPLICIT_CONVERSION`, `E_INDEX_OUT_OF_RANGE`, `E_INFERENCE_BUDGET`, `E_INOUT_OVERLAP`, `E_INTRINSIC_OUTSIDE_PRELUDE`, `E_INVALID_TRY`, `E_ITER_INVALIDATED`, `E_KEY_NOT_FOUND`, `E_LONE_SURROGATE`, `E_MISSING_BOUND`, `E_MISSING_FIELD`, `E_MOVE_OUT_OF_PLACE`, `E_NONEXHAUSTIVE_MATCH`, `E_NOT_CALLABLE`, `E_NO_METHOD`, `E_OBJECT_IN_FROZEN`, `E_OVERFLOW`, `E_PRIVATE_ITEM`, `E_PROFILE_NOT_FIRST`, `E_PROFILE_REQUIREMENT`, `E_REFINEMENT`, `E_REFINEMENT_FAILED`, `E_REGION_ESCAPE`, `E_RESOURCE_IN_OBJECT`, `E_RESOURCE_IN_REGION`, `E_RESOURCE_UNCLOSED`, `E_RESULT_DISCARDED`, `E_SHADOW_SAME_BLOCK`, `E_STACK_OVERFLOW`, `E_TEST_NONDET_UNDECLARED`, `E_TYPE_MISMATCH`, `E_UNEXPECTED_CHARACTER`, `E_UNEXPECTED_EOF`, `E_UNEXPECTED_TOKEN`, `E_UNKNOWN_FIELD`, `E_UNREACHABLE`, `E_UNRESOLVED_NAME`, `E_UNSUPPORTED`, `E_UNSUPPORTED_TARGET`, `E_UNTERMINATED_STRING`, `E_UNWRAP_ERR`, `E_UNWRAP_NONE`, `E_USE_AFTER_MOVE`, `E_VIEW_ACROSS_AWAIT`, `E_VIEW_STORED`, `N_INCOMPLETE`, `W_CONTRACT_ASSERTED_NOT_PROVED`.

[observed] Shared interfaces changed: **none** in `laser-core`, `ast.rs`,
`tables.rs`, or `types.rs`. Added CLI public entry point `run_with_io(args,
stdin, stdout, stderr)` while retaining `run(args, stdin, stdout)` as its
stderr-defaulting wrapper. Other new modules/helpers and argument variants are
crate-private. Zero external crates; every Rust source remains below 1,500 lines.

[observed] Integration can take the two lane commits in order. Resolve the
marked upstream API adapters as described above, then rerun the listed checks
with the syntax, checker, Pilot and corpus lane changes together.
