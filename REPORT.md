# i2-corpus completion report — 2026-10-21

## Scope and governing context

[observed] Read `.lane/common.md`, `.lane/brief.md`, all five preceding lane
reports, AGENTS.md, repository rules/scope fence, LLP 0000, foundation/current,
LLP 0001.018 §§2–3 and §6, the requested language amendment diff,
`std/prelude.lsr`, and LLP 0007. Applied `llp-orient` and `style`.
`.lane/addendum-pass2.md` was absent; no additional pass-two instructions were
available. Foundation remains empty and the covering documents remain Draft.

[observed] The governing implemented amendments are LLP 0007 P16–P24,
LLP 0001.018#36-resources-outcomes-and-obligations, and the language rules for
callbacks, explicit discards, collections, refinements, contracts, capabilities,
and unreachable graphs. Orientation handoff: none. No design or process apparatus
was added. Work stayed in this worktree; no agents, other machines, branches,
stashes or pushes were used. Changes are confined to the three owned paths and
this requested report. Checkpoint: `e170255`.

## Delivered

[observed] The subscription client obtains one origin-bound HttpClient in
`create_client`; observation paths call `get`. The new public `write` returns
`Future<Result<Receipt, OpError<NetError>>>`, records a uniquely identified
pending write while the future is running, posts the body, and removes its
pending entry through PendingGuard cleanup. Outcome ownership passes to the
caller. The five added tests cover a committed response, certified failure,
and lost acknowledgement discharged through acceptance with a reason, transfer
to an externally owned Resolver followed by Committed/drain, and direct resolve.

[observed] Two new counterexamples require `E_RESOURCE_UNCLOSED` when Unknown
is dropped, and `E_ASSERT_FAILED` when a caller labels a cancelled submitted
write “not sent.” The latter explicitly discharges Unknown, retires its late
completion, and pins `not_sent = false` in the assertion report. This avoids
mistaking an unrelated cleanup failure for the intended counterexample.

[observed] All old CLI/session/review programs use the new HTTP API and explicit
fallible discards. Census assertions use `unreachable_cycles` and
`unreachable_cycle_objects`; unreachable cycles succeed with their counts pinned.
The existing subscription retention checkpoints still measure 2/10/2/0 reachable
objects and buffer/token-only retention by the pending host operation.

[observed] Added **32 conformance fixtures**, bringing the main corpus from
59 to 91. They exercise record updates in all three forms; borrowed/owned
callbacks and both rejection directions; Result/Option discards; required and
all three collision policies; insertion-ordered HashMap/HashSet; Patch;
newtypes/refinements; contracts/old and the asserted warning; popcount/ctz/clz/fma;
collection/text helpers; Random/Env/Fs fakes, rights and anchored Escapes; Timer
and scope waits/deadlines/drain; short-circuit assertion observations; three
Rust-spelling divergences; exact stdout; typed Schema and JSON number lexemes.
CLI tests also verify the 29-entry divergence query, human hints, oracle
storage/access/context including write obligations, and `fmt --package`.

[observed] Reviewed all **66 runtime goldens** against the fixture notes before
recording them. Changes include the renamed census fields, empty or live
`root_sets.unresolved`, HTTP narrowing/get traces, richer assertions and
formatted-source spans. Independent assertions remain: the real/no-op mutators
print 1/0; reversed listeners still fail; old-generation and closed registrations
cannot deliver; the FMA fixture distinguishes single from double rounding.

[observed] The fixture runner now checks application bytes separately from
records. `//! stdout: "JSON string"` gives an inline expectation;
`//! stdout: relative/path` reads bytes relative to the fixture. Omission means
empty stdout. Run fixtures request `--records /dev/stderr`; deterministic replay
checks both streams and exit status. Header syntax, byte mismatches, both
expectation forms, and replay differences have regressions. All independent
record/stdout failures are reported together.

[observed] `laser fmt` originally erased `//!` fixture directives because the
syntax printer intentionally drops ordinary comments. The owned CLI formatter
now preserves leading fixture headers, including during package materialization.
The oracle's governing references are doc comments so the printer preserves them.
Ran formatting on all **107** example/corpus sources: **104** format successfully;
three intentional lexical errors refuse formatting and remain unchanged. A repeat
pass changes zero files and preserves all **235** IDs. Record forms are explicit.

## Verification

[observed] Final commands and results:

| Command | Result |
| --- | --- |
| `cargo fmt -p laser-cli -- --check` | Pass; other compiler crates unchanged |
| `cargo build --workspace` | Pass |
| `cargo test -p laser-cli` | 77 passed, 0 failed, 1 existing manual budget test ignored |
| `cargo test --workspace` | 393 passed, 0 failed, 1 existing manual budget test ignored |
| `cargo test -p laser-cli --test conformance -- --nocapture` | 91 corpus + 12 subscription negatives passed, 0 unverified, 0 mismatches |
| `cargo test -p laser-cli --test cli oracle_suites_pass_and_subscription_pins_pending_and_drained_retention` | Subscription 15/15 and key encoder 4/4; retention checkpoints pinned |
| `./target/debug/laser check examples/subscription/client.lsr examples/subscription/tests.lsr` | 0 errors, 0 warnings |
| `./target/debug/laser test examples/key_encoder` | 4 passed, 0 failed, 0 errors |
| `npm run check` | Pass: caps, 22 caps regressions, issues, LLP validation |
| `git diff --check` | Pass |

[observed] `laser test examples/subscription` intentionally includes negative
files and exits 1; every positive test still passes. The oracle integration test
copies only `client.lsr`, `tests.lsr`, and `package.json` into an isolated package
and requires a clean 15-test result. No discovery/exclusion policy changed.

[observed] Final main-corpus counts, all verified:

| Area | Check | Run | Test | Total |
| --- | ---: | ---: | ---: | ---: |
| assertions | 0 | 1 | 0 | 1 |
| async | 0 | 0 | 5 | 5 |
| capabilities | 2 | 0 | 3 | 5 |
| collections | 1 | 0 | 4 | 5 |
| contracts | 0 | 2 | 1 | 3 |
| determinism | 0 | 3 | 0 | 3 |
| divergences | 3 | 0 | 0 | 3 |
| effects | 3 | 0 | 0 | 3 |
| forms | 3 | 1 | 1 | 5 |
| holes | 0 | 1 | 1 | 2 |
| items | 3 | 1 | 1 | 5 |
| json | 0 | 0 | 2 | 2 |
| lexical | 3 | 0 | 0 | 3 |
| listeners | 0 | 0 | 5 | 5 |
| match | 1 | 1 | 0 | 2 |
| newtypes | 1 | 1 | 1 | 3 |
| numeric | 0 | 3 | 4 | 7 |
| regions | 3 | 1 | 0 | 4 |
| resources | 1 | 1 | 1 | 3 |
| retention | 0 | 2 | 1 | 3 |
| strings | 1 | 1 | 1 | 3 |
| traps | 0 | 6 | 0 | 6 |
| types | 1 | 1 | 0 | 2 |
| views | 7 | 0 | 1 | 8 |
| **Total** | **33** | **26** | **32** | **91** |

[observed] Subscription negatives: 4 check, 5 run, 3 test = 12. Example positives:
15 subscription and 4 key-encoder tests. Rust test counts include the aggregate
fixture runners; these are not 103 additional Rust test functions.

## Upstream defect and limits

[observed] **Inferred typed JSON decoders pass checking but trap at runtime.**
`crates/laser-pilot/src/eval/schema.rs:33–37` requires a Schema type on the
explicit type-argument stack instead of using the inferred checked result type.
This complete source checks with 0 errors/warnings, but both tests trap with
`E_TYPE_MISMATCH: expected explicit Schema type argument`:

```text
#[derive(Schema)]
value type Row = { n: i53 }
test "inferred decode" {
  let row: Row = json.decode(b"{\"n\":1}", json.limits()).unwrap()
  assert row.n == 1
}
test "inferred from_value" {
  let value = json.to_value(Row { n: 1 })
  let row: Row = json.from_value(value).unwrap()
  assert row.n == 1
}
```

[inferred] Expected: both decoded values have `n == 1`, consistent with the
accepted annotations and generic signatures. Integration should consume the
checker-resolved substitution, or reject inference explicitly if it remains
unsupported. The corpus uses working `json.decode<Row>` and
`json.from_value<Row>` forms without weakening its assertions. No compiler
crate was patched, and no expected-success golden was replaced with this trap.

[observed] There is no production inference-budget override; the only override
is `#[cfg(test)]` on the private Checker. No `E_INFERENCE_BUDGET` source fixture
was invented. The existing sema deterministic-budget test passes in the workspace.

[observed] The three lexical fixtures that cannot format are
`lexical/unexpected_character`, `lexical/unterminated_string`, and
`strings/surrogate`. Standalone `.session.jsonl` proposal scripts remain
unverified; live-pipe tests cover the implemented protocol. The existing CLI
session fake-installation refusal remains, as reported by the wiring lane;
new fake behavior is exercised through Laser test APIs. No new LANE-STUB was
introduced. Native allocation accounting, actual HTTP/TLS, and other pre-existing
runtime limits are not claimed by these tests.

## Decisions and interfaces

[inferred] Decisions where the brief left implementation choices open:

- `create_client` takes an explicit origin and unwraps the narrowing result;
  invalid configuration traps. It stores HttpClient instead of Net.
- Write keys are origin-relative paths. Pending state begins when the future
  runs, not when it is merely constructed. A per-client generation identifies
  entries independently of duplicate keys. Cleanup removes pending metadata;
  it never resolves the caller's business uncertainty.
- Stdout defaults to empty and comparisons are byte-exact; a quoted header is
  a JSON string and an unquoted header is a relative file path. Only run mode
  permits a stdout expectation.
- Fixture directives are preserved by the CLI, while ordinary syntax comments
  retain the printer's existing behavior. Relevant oracle rationale uses
  supported doc comments. No compiler AST/trivia change was needed.

[observed] Shared compiler interfaces changed: **none** in `laser-core`,
`ast.rs`, `tables.rs`, `types.rs`, or `std/prelude.lsr`. The runner's public
Fixture adds `stdout: Option<String>`; `run_directory_with`'s callback returns
`(exit, records_text, stdout_bytes)` instead of `(exit, records_text)`. All
in-tree callers are migrated. Example interfaces add the `create_client` origin,
replace `Client.net` with `Client.http`, add `ClientState.next_write`, and expose
`write`; no prelude signature changed.

## Diagnostic inventory and integration

[observed] **No new diagnostic code is emitted by this lane.** Runner failures
are descriptive comparison errors. Existing CLI producers and compiler/runtime
diagnostic forwarding are unchanged. Newly covered diagnostics are
`E_RESULT_DISCARDED`, `E_REFINEMENT`, `E_CONTRACT`, and
`W_CONTRACT_ASSERTED_NOT_PROVED`; divergent Rust spellings pin D020–D022.

[observed] Complete diagnostic vocabulary asserted by the delivered corpus:
`E_ACCESS_CONFLICT`, `E_ARITY`, `E_ASSERT_FAILED`, `E_CAPABILITY_NOT_PROVIDED`,
`E_CLOSURE_CAPTURES_VIEW`, `E_CONTRACT`, `E_DIVIDE_BY_ZERO`,
`E_EFFECT_NOT_DECLARED`, `E_FORGED_CAPABILITY`, `E_ITER_INVALIDATED`,
`E_LONE_SURROGATE`, `E_NONEXHAUSTIVE_MATCH`, `E_OBJECT_IN_FROZEN`, `E_OVERFLOW`,
`E_REFINEMENT`, `E_REGION_ESCAPE`, `E_RESOURCE_IN_REGION`, `E_RESOURCE_UNCLOSED`,
`E_RESULT_DISCARDED`, `E_TYPE_MISMATCH`, `E_UNEXPECTED_CHARACTER`,
`E_UNRESOLVED_NAME`, `E_UNSUPPORTED`, `E_UNTERMINATED_STRING`,
`E_USE_AFTER_MOVE`, `E_VIEW_STORED`, `W_CONTRACT_ASSERTED_NOT_PROVED`.

[observed] Integrate the checkpoint and final commits in order atop the syntax,
sema, Pilot, CLI and wiring commits already present in this checkout. Keep the
new fixture headers and associated goldens together. The reported JSON inference
defect remains upstream work; all delivered acceptance commands pass using the
explicit form. Scratch traces and verification logs under ignored `.lane/` are
local evidence, not required integration artifacts; the commands above reproduce
the results.
