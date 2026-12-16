# Contract CLI command group

**Experimental. Keep shipping Rust.** No coverage row rose after the
ownership pass. Assignment sizes count newline characters in the
eight files at Exact3 fa6a2bcc0b. Compiler 3214567e is recorded in
evidence.json.

| Highest rung | Files | Assigned Rust lines | Status |
|---|---:|---:|---|
| 0 | 4 | 740 | Test files awaiting complete replay |
| 1 | 0 | 0 | |
| 2 | 4 | 1,900 | Unix verify complete, three source files partial |
| 3 and 4 | 0 | 0 | |
| Total | 8 | 2,640 | 118 complete, 1,782 partial, 740 untouched |

## Changes and remaining work

| File | What the current CLI gets from K | What still blocks the file |
|---|---|---|
| src/main.rs · 950 | A typed route, accepted argument offsets for ten handlers, flags, usage, streams and status. | Live producer results, including editor symbols. Rust still handles reports and output formatting. |
| src/build.rs · 636 | A borrowed option view, diagnostic array framing, and ordered compile, target, declaration, TS and publication requests. | The advised compiler result with a plan, source map and warnings. Rust still owns producer refusals, advice and publication payloads. |
| src/build/ts.rs · 196 | Unix driver selection, plan source filtering, JSON request construction, Ok array decoding, IBC validation and publication order. | Serde's Result diagnostic decoder for Err fields, spans and exact malformed-input errors. The Unix adapter also calls environment, filesystem, process and pipe APIs. |
| src/verify.rs · 118 | K owns the request sequence, cwd, arguments, output and exit. | Complete on Unix at rung 2. Host canonicalizes, probes and executes Cargo. |

The TS request and reply loans are bounded by u32. Growth saturates
at u32::MAX. The adapter does not stream an aggregate name table or
message over that limit. Windows is unverified. No float parameter
is exposed by the command entries.

Each remaining file has a minimal K test in repro/ with its size and
first missing operation recorded in the lane's BLOCKERS.md. Seven
probes passed on all three laser test arms. The following four test
files have no complete replay.

- ahead.rs (194) needs disk and overlay compilation diagnostics. The
  merged K driver requests stages 10 and 11 but needs their replies.
- build_refusals.rs (218) needs the native TS pack for grant and type
  checks. The Rust case returns early without EXACT_TS_TOOLS_DIR.
- build_warnings.rs (129) needs a source check with revision-pinned
  fixes. The edits provider can hash both revisions and count supplied
  diagnostics.
- tests/it/main.rs (199) registers modules and supplies exact_runner.
  No standalone command input exists. Full registration coverage
  requires all the registered modules.

## Verification

Before editing, ./check.sh passed its comparison with 510 cases per
target, four million generated comparisons and seven modules. Lean
approved 252 sites with 146 residual checks. The original Rust tests
already failed. The rerun used the same compiler.

The first post-edit generated dispatch run failed for
`["build", "--stdin-as", "", ""]`. K returned 12 for the last
argument and 11 for the overlay. A pointer-based observer found the
same empty string at 11 twice. Distinct reserved allocations fixed
the oracle and the case is now explicit. A subsequent run stopped
at the vocabulary stage with AssertionError because its syntax vendor
lacked cs_argument_overflows. The command stages current providers in
scratch and checks their bytes before using the unchanged join.

- Nine implementation modules passed direct Lean checks, with 328
  approved sites and 179 runtime checks. The typed build view removed
  one indexed access, changing build_flow from 42/58 to 41/57 with
  16 residual checks in both versions.
- All 577 cases passed on each of optimized native, ASan/UBSan, Pilot
  and wasm32. There are 474 committed observations. The seeded native
  runs checked one million inputs each for options, verify, TS payloads,
  request construction, reply recognition and dispatch. The request
  harness uses the plan's host-source predicate and Serde on loaned
  names. The reply harness checks successful decoding against Serde
  and distinguishes non-success, without comparing the public errors
  in K. Five vocabulary commands matched the pinned stock binary.
- The mutation audit rejected 355 of 360 changes with zero timeouts.
  The five annotated equivalents are in mutation-survivors.tsv. Two
  new delimiter vectors caught both survivors of the initial reply
  sweep. The final comparison reused eight verified samples and
  rechecked only ts_reply using two jobs and the Wasm fast stage.
- All 11 live entries rejected a skipped K call and a post-call
  substitution of Rust's answer. The latter probe first changed K's
  returned value and checked the observable effect. The two controls
  are independent.
- The full ./check.sh comparison exited 0. Both cargo test commands
  exited 101 with exactly the same named failures. Contract had
  2,275 passes, 116 failures, two ignored tests and one isolated
  abort in stack_depth::deep_whens_fit_a_small_stack. The output was
  "fatal runtime error: stack overflow, aborting". The other 14 stack
  tests passed. Failed targets were compile_cost, it, llp1248_wave1,
  pages, ported and vnext. See evidence.json for each failing name.
- Each run of exact-agent-mcp passed 19 tests through the Rust library.
  Both runs reported all 12 assigned cases as ok, including the native
  TS early return. Neither package lost a test or gained a failure.
  The dependent library path and remaining Rust work preclude rung 3.

## Performance and disposition

For 130,000 option parses the median times were 11.77 ms K and
0.82 ms Rust. The median paired ratio was 11.17×. The K output loan
uses 32 bytes and Rust's result 104 bytes, excluding the inputs.
All three 15-round integrated workloads produced identical streams,
statuses and artifacts in all four arms. Median overlay/matched ratios
were 0.775 for usage, 0.788 for a warning build and 0.827 for a fixture
TS build. Their respective ranges were 0.037–130.021, 0.070–40.825
and 0.220–2.640. The TS child is synthetic. The Cargo release arm
used the shipping sources with LTO disabled. See research.md for
paired comparisons, peak RSS and links to the samples. No speed
claim or adoption is justified.

Resolve the missing producer and decoder operations and repeat with
the real TS pack on a passing baseline. The lane brief bars outside
review. Astra 6.3, Fable and Neon seats remain open.

## Repository checks

The aggregate npm run check timed out. After the final merge all seven
budgets, 22 caps tests and issue formatting passed. The last stage
reported "LLP references and metadata: spawnSync python3 ETIMEDOUT"
and "2 check(s) failed in 60.01s." Earlier runs also exhausted the
budget during caps tests or issue format. Separate runs passed both
and python3 ref-check reported 337 LLP documents, 2,477 references in
74,507 files, zero errors and zero unchecked. The aggregate remains red.
