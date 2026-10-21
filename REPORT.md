# Lane 4d report — second CLI/session review

[observed] Completed S1–S10 and G1–G10 in the assigned CLI, example, and
conformance scope. No shared crate interfaces changed; no sema or Pilot files
were edited. The implementation is dependency-free. Main fix commit:
`05210a1`; the final commit adds the private-type/path boundary fixes and this
report.

## What works and evidence

[observed] Final verification:

- `cargo fmt -p laser-cli` completed.
- `cargo build --workspace` passed.
- `cargo test -p laser-cli` passed: 28 library tests, 21 CLI integration tests,
  8 conformance-runner tests, and 7 live-session tests. The existing manual
  performance test remains ignored.
- `cargo test --workspace` passed across all crates, with no unrelated failures.
- `npm run check` passed; the final staged-file run is recorded below.
- `target/debug/laser test examples/key_encoder` exits 0: 4 passed, 0 failed,
  0 errors.
- `target/debug/laser test examples/subscription` exits 1 as required by its
  deliberate negatives: 11 passed, 1 failed, 21 diagnostics. All ten tests from
  `examples/subscription/tests.lsr` pass; the extra passing test and deliberately
  failing listener test belong to the negative fixtures. The CLI regression
  checks each positive test by name, rather than counting unrelated results.

[observed] Regression sources are
`crates/laser-cli/src/review_tests.rs`, the query tests in
`crates/laser-cli/src/query.rs`, and the CLI/live-session integration suites.
Non-agreed behavioral findings were reproduced against the starting executable
or its directly inspected output path before replacement; none was dismissed
as not reproducible.

| Finding | Reproduction and resulting regression |
| --- | --- |
| S1 | Same-spelled `a.A<i53>` was accepted as `b.A<i53>`. Retained roots now store semantic `Ty` values, including declaration IDs and arguments. Concrete checked aliases preserve private nominal identity across modules. Tests cover two private `A<T>` declarations and a private generic argument crossing three modules. |
| S2 | Rebinding integer `x` to a suspended string let a string operation check and then trap on the old integer. Types now wait beside their pending task until runtime publication. The old integer remains usable while pending; string operations work after completion. |
| S3 / G1 | With `a.lsr` and `a/b.lsr`, `module: "a"` called the package-root function. Selection now uses the saved package-relative checker mapping. Root is the default, file-stem aliases are rejected, implicit parent modules work, and `a.b/` versus `a/b/` ambiguity is rejected. |
| S4 / G9 | Generation validation was conditional on the request containing the field. After the first eval/test execution, `step`, `clock`, `state`, and `retention` require the current generation. Tests reset and create a replacement task, then reject both missing and old generations on all four operations. |
| S5 / G10 | The positive unsubscribe assertion explicitly accepted an `E_USE_AFTER_MOVE` trap. It now requires exactly `passed`, and the live-pipe test passes. |
| S6 | Retaining `{ 42 }` returned 42 but checked later arithmetic as unit. A wildcard let supplies a value-producing context during checking; runtime executes the original expression. Regressions cover arithmetic and names that would collide with a synthetic result binding. |
| S7 | Merely evaluating `"owned_root"` rejected reuse of an unrelated owned list root. Root discovery now walks parsed lexical free names, respecting let, closure, loop, match, region, and provide bindings. String/comment and local-shadowing regressions pass; actual owned-root reuse remains rejected. |
| S8 / G3 | `query symbols` labelled both a hole and an unresolved function complete, and removed `todo` from the signature. Symbols now invokes sema, retains partial results, reads checked item states, and preserves syntactic holes. Tests pin direct holes, callers, invalid neighbors, and valid neighbors. |
| S9 / G7 | A literal backslash filename loaded in the root module but became a submodule on eval recheck. Rechecking now reuses the load-time path mapping. Virtual paths normalize actual components, including `.` and `..`; literal backslashes remain filename characters on Unix. |
| S10 | The batch test forwarding loop emitted trace records without adding a revision. Every forwarded event now carries the compilation revision, with regression assertions over all emitted records. |
| G2 | Package diagnostics prevented both batch and session test results entirely. Each test now runs only when its recorded closure is complete; other tests return `incomplete`, beside diagnostics. Tests cover clean, invalid-dependency, and hole-dependency closures in both entry points, plus the real subscription directory. |
| G4 | An undeclared hole returned `effects: []`, `origin: inferred`. It now returns null/unknown with a hole explanation. Declared hole rows remain available as declared facts; incomplete inferred callers and invalid inferred bodies return unknown. |
| G5 | Two installations with statuses 200 and 201 returned 200 on the first fetch. Each `fakes` now replaces the unused CLI script. Regressions verify 201, no surplus completion, and replacement after an invalid step request. |
| G6 | A type query pulled in a broken nested directory and supplied no storage/sharing fields. Queries now load only same-directory `.lsr` neighbors and return checked `storage` and `sharing`. Tests retain neighbor resolution and pin object/managed and primitive/value/owned results while a nested module is broken. |
| G8 | Retaining `let n = 42` created an unresolvable root. A non-expression tail now retains unit; a later eval resolves that unit root. |

## Integration decisions

[inferred] These are implementation choices within the requested fixes; they
are not newly ratified language rules:

- A pending reassignment leaves the previous value/type pair visible. Its new
  type publishes on successful completion, and pending type bookkeeping clears
  on load/reset.
- In-memory load paths are package-relative. Filesystem loads use canonical real
  paths to derive the package mapping once. Every eval reuses that mapping,
  even if the filesystem or supplied spelling later differs.
- Retained semantic types are normalized back to loaded declarations by syntax
  identity. Synthetic, concrete aliases are checked in their declaring modules
  so a private type can remain private while its retained value stays usable.
  No original declaration visibility is changed. Accessor return types are
  checked against the retained semantic type before execution.
- A test whose checked closure is invalid or incomplete is classified before
  execution. It earns no runtime trace. Package diagnostics still make the
  batch exit/session `ok` unsuccessful even when selected clean tests pass.
- Generation becomes required for the four live operations after the first
  eval/test execution and remains required across reset/load. Supplying a stale
  generation is rejected on any operation, as before.
- Storage/sharing query fields use `owned`, `managed`, `view`, or
  `region:<binding>` storage and `value`, `object`, `frozen`, or `view` sharing.
  Unknown checked types produce null fields.

## Missing, stubbed, and cross-lane notes

[observed] There is one labelled `LANE-STUB` in
`crates/laser-cli/src/session.rs`: Pilot's public `Session::install_net` still
appends to a private queue. This lane cannot edit Pilot. The CLI therefore owns
unused completions and hands Pilot one completion only when an operation or
reset-retirement record can consume it. Invalid task IDs are rejected before
any handoff. Session tests receive an isolated copy of the installed script,
matching the prior per-test behavior. A future Pilot replacement setter can
remove this adapter; current CLI behavior is covered and working.

[observed] Existing owned-result reuse and prior-eval dynamic-closure reuse
restrictions remain explicit `E_UNSUPPORTED` boundaries. The historical
`.session.jsonl` proposal files still contain proposed request spellings; the
subscription integration test adapts that file, now selects the root module,
and strictly checks the unsubscribe result. The independent live-session suite
covers pending/drained retention, cancellation, reset retirement, invalidated
state, bounded snapshots, and deterministic stepping. The separate historical
orphan-cycle and partial-mutation protocol scripts are not newly certified by
this lane.

[observed] No Pilot report listing changed fixtures was present in `.lane/` at
handoff. All 59 conformance fixtures and all ten subscription negatives pass
their independent expectations. Only `holes/reached.expected.jsonl` changed:
its fixture note now explains preflight incompleteness. I read the source and
new output, removed the obsolete task/error/census records, and pinned the
incomplete test span, zero passed, one failed, and zero diagnostics. Other
runtime goldens were preserved. The example already stores the spawned task
in `Subscription` and closes it synchronously; no language-source change was
needed for the addendum.

## Diagnostic codes

[observed] No new diagnostic codes. CLI-originated errors are
`E_DOMAIN_INVALID`, `E_IDENTITY_DUPLICATE`, `E_TYPE_MISMATCH`,
`E_UNEXPECTED_TOKEN`, `E_UNRESOLVED_NAME`, `E_UNSUPPORTED`, and
`E_UNSUPPORTED_TARGET`. Parsing, semantic checking, and Pilot errors continue
to be forwarded under their original codes; their existing explanation pages
are embedded from `crates/laser-cli/why/`. Incomplete preflight results add no
new diagnostic code.

[observed] Final repository check: `npm run check` exited 0 in 4.97 seconds;
22/22 caps regressions passed, issue formatting passed, and LLP validation
reported 117 documents, 231 references, zero errors, and zero unchecked refs.
