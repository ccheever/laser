# S4 homes: split-first proof attempt

[inferred] Lane sc-s4homes, session 1, 2026-10-25. Governing context:
[LLP 0002.003 §11.5](../../../../llp/0002.003-validated-native-backend.rfc.md#115-for-ccheever),
[§11.7](../../../../llp/0002.003-validated-native-backend.rfc.md#117-s3-the-generic-verified-lowering-proved),
[§11.8](../../../../llp/0002.003-validated-native-backend.rfc.md#118-s4-the-route),
[SEARCH](../../../../showcase/SEARCH.md), [LOWERING](../../../../showcase/LOWERING.md).
Foundation is empty; these are Draft/current. Scope is the generic scalar
lowering, its home relation, and an opt-in experimental image. No frozen IR,
S3 source, default image, admission gate, literal or receipt is edited.
Hand-off: none; no new process apparatus beyond this requested split/report.

## Headline and isolation

[inferred] Target, exactly the public S3 statement's shape:

```lean
Validator.Lower.FragmentV1.S4Homes.lexer_encoded_refines :
  Refines lexerS3 S4Homes.lexerImage.toArtifact
```

[observed] `lexerS3` is the existing frozen S2 IR with only its S3 frame-size
adaptation. `S4Homes.lexerImage` is defined from
`(S4Homes.compiler nozeroWide).compile_with lexerS3 lexerAllocation`;
R1 proves success and rules out its fallback. `Refines` retains universal
coverage, raw entry, observation, all safety monitors, immutable memory and ABI.
This is an **unproved attempt**, not an accepted image or a receipt.

[inferred] Decision: parallel generic package in `validator-s4homes/S4Homes/`, sharing
S3's allocator, symbolic item types, resolver, encoder, layout and raw machine
model. Generalizing S3's existing files would alter the audited sources and
receipt, forbidden by the brief. A small parallel scalar recipe generator
is cheaper and isolates admissions. It takes `LoweringOptions` (wide homes,
defined-only initialization); no lexer-specific lowering or changed source IR.
`StateRel` keeps every S3 field except unconditional `homeStorage`.
Existing `BindingRel` already requires canonical, fully initialized eight-byte
memory for each **defined** cell; undefined cells impose no value obligation.

## Rows and exact interfaces

[inferred] All names below are in `Validator.Lower.FragmentV1.S4Homes`.
Definitions of `HomeLaws`, `NextCorrect`, `IngressCorrect`, `TerminalCorrect`
and the modified `StateRel` are in the named files; the predicates contain no
execution oracle or successful whole-run premise. Estimates are remaining
lane-minutes, not elapsed measurements.

| Row | Files | Initial estimate | State |
|---|---|---:|---|
| R1 exact configured compilation | `Compiler.lean`, `Attempt.lean`; bounded evaluation modules if needed | 45–75 | open |
| R2 full-width load/store/initialization/safety laws | `Homes.lean`; reused `CompactMemory`, `SlotValues`, `CompactSafety` | 20–40 | closed |
| R3 every generic next transition, calls and returns included | `Relation.lean`, `Attempt.lean`; configured expression/statement/frame simulations | 150–240 | open |
| R4 raw ingress and terminal completion | `Attempt.lean`; configured entry and return recipe proofs | 90–150 | open |
| R5 finite-run and public headline assembly | `Attempt.lean`, reused S3 source/memory and raw refinement lemmas | 10–20 | closed |

```lean
-- R1
 theorem lexer_compiles :
   (compiler nozeroWide).compile_with lexerS3 lexerAllocation = .ok lexerImage

-- R2; HomeLaws spells out all four universally quantified statements:
-- load canonical 8 bytes; store exactly writeLE 8 of valueBits;
-- all eight stored bytes initialize from arbitrary memory;
-- store safe from frame bounds, with no initialized-destination premise.
 theorem home_laws : HomeLaws

-- R3
 theorem step_simulates (p : Program) (candidate : AllocationCandidate) (image : Image)
   (compiled : (compiler nozeroWide).compile_with p candidate = .ok image)
   (homes : HomeLaws) : NextCorrect p image

-- R4
 theorem boundary_correct (p : Program) (candidate : AllocationCandidate) (image : Image)
   (compiled : (compiler nozeroWide).compile_with p candidate = .ok image)
   (homes : HomeLaws) : IngressCorrect p image ∧ TerminalCorrect p image

-- R5, proved assembly, without any additional admitted body:
 theorem finite_run (p : Program) (image : Image) (placement : ImagePlacement p image)
   (steps : NextCorrect p image) (terminal : TerminalCorrect p image)
   (a : EntryInput) (fuel : Nat) (ir : Config) (s : FragmentV1Machine.State)
   (observation : Observation) (hr : StateRel p image a ir s)
   (ho : observeResult a (run p fuel ir) = some observation)
   (hs : AccessSafe p a fuel ir) : MachineCompletion image a s observation
```

[inferred] Dependency assembly: R1 supplies shared placement/compatibility
and coverage; R2 is passed to R3 and R4; R3 plus R4's terminal part are used
by finite-fuel induction R5; R4's ingress gives a real safe encoded prefix;
R5 prepends it to the completion, reuses the frozen IR's existing positive
`source_completion` and region-memory bridge, and applies the unchanged
`refinesAt_of_raw_completion` and `completed_run_abi`. No caller supplies an
IR execution, StateRel, initialized homes or function summary at the headline.

[observed] Initial, exhaustive temporary-admission inventory:

- `S4Homes.lexer_compiles`, `S4Homes.step_simulates`,
  `S4Homes.boundary_correct` in `S4Homes/Attempt.lean`.
- `S4Homes.home_laws` in `S4Homes/Homes.lean`.

[inferred] Only this branch's brief authorizes these four temporary `sorry`
bodies. S3 imports none of the new package; all are outside its axiom closure.
Each closure below will update the inventory. `#print axioms` of the provisional
headline must expose its admissions; it is never described as proved.

## Compiler variant

[observed] `nozeroWide = ⟨true, true⟩` omits the whole undefined-local zero
prefix (including its scratch constant) and uses `.x` for every scalar home
memory access, including parameter-register reloads and indirect referents.
It leaves field/buffer accesses typed, all offsets/frames/allocation/call
spills unchanged, and preserves the same frozen IR. The configuration can
also express legacy widths/eager initialization and the two individual options.

[inferred] Documented variant of the measured `nozero-wide`: additionally
widen indirect home loads/stores. A generic first assignment through an inout
must initialize and canonicalize its complete referent from arbitrary backing
bytes; widening avoids a hidden reliance on earlier zeroing. The prototype
only widened direct homes. This decision is lane reasoning, not a human
confirmation. No timing is claimed for the changed words yet.

[observed] First compiler export: 11,542 words / 46,168 bytes, SHA-256
`650cbfbd6c967fe8af445653fd79959b78503bbc6c10f6a9ef59df9e1557252c`.
Generated manifests, assembly, bytes, logs and executables are confined to
`showcase/lexer/arm-d/experiments/raw/s4homes/` (ignored bulk).

## Milestones (UTC, date -u)

[observed] Start: `2026-10-25T21:30:22Z`. Split deadline: `22:15:22Z`;
one-hour STATUS: `22:30:22Z`; stop proving: `23:30:22Z`;
hard deadline: `2026-10-26T00:00:22Z`.

[observed] Configuration/guarantees built and image exported by
`2026-10-25T21:34:47Z`. Split/assembly build and behavioral validation pending.

[observed] `2026-10-25T21:38:12Z`: split file and R5 assembly building
(`lake build Validator.Lower.FragmentV1.S4Homes.Attempt`, 3,170 jobs).
`segment_prefix` and `finite_run` report only the standard three axioms;
the provisional headline correctly reports `sorryAx`.

[observed] `2026-10-25T21:36:17Z`: compiler-emitted variant span-equal on
all **310 dev files**, zero differences/failures; **32 projected goldens**
pass. Loaded extent is 46,168 bytes with the compiler-export SHA above.
The experimental executable SHA-256 is
`4a6ac34e9889b35ef50c5f3b43d4f5234b3719dbc54d6e683397b7831d5dc532`.

[observed] R2 closed at `2026-10-25T21:39:15Z`: `lake build Validator.Lower.FragmentV1.S4Homes.Homes`
passes; `home_laws` uses only the standard three axioms. Its `sorry` is removed.
Remaining temporary admissions: R1 `lexer_compiles`, R3 `step_simulates`,
R4 `boundary_correct`, all in `Attempt.lean`.

[observed] Receipt constraint discovered while checking deployment:
`Validator.S3.LiteralReceipt.contents` and `check_literal.py:receipt_contents`
hash **all** non-hidden Lean sources under `validator/`, not only imports.
Adding a parallel module in that root invalidates the receipt even outside
S3's closure. [inferred] Therefore the new generic package lives at the sibling
`validator-s4homes/`, with a local `../validator` Lake dependency reusing its
warm build. No original Lake configuration is changed. The split stays here
as requested. All new Lean file references above now resolve under
`validator-s4homes/S4Homes/`; the provisional namespace is unchanged.

[observed] After relocation, `python3 -I showcase/lexer/arm-d/check_literal.py`
passes with the unchanged S3 receipt: **17,785 words / 71,140 bytes**, SHA-256
`af972a8a11b41b749a3e1d48ffbc914c55ba2e3758b9de1dc07544c9f3bee9f9`.

[observed] The compiler variant and measured prototype have the same 46,168-byte
extent and differ at **exactly four words**: byte offsets `0x4b20` (indirect
load) and `0x8e60`, `0xb110`, `0xb164` (indirect stores), all changing w to x.
This was checked on independently assembled Mach-O text extents with SDK
disassembly, recorded in `raw/s4homes/prototype-differences.json`.

## STATUS — early stop: memory / sandbox

[observed] At `2026-10-25T21:46:30Z` the monolithic R1 success-tag probe's
resident memory reached **52.44 GiB**. Proving stopped immediately. The probe
was launched by the existing ignored `experiments/raw/monitor.py`, which uses
`start_new_session=True`. Interrupting that tool session stopped its monitor
but left its detached lake group running. Signals from a later sandboxed
command were rejected with `Operation not permitted`. An asynchronous host
termination request was sent for the recorded **lake group 50352**, Lean child
**50362**. No further Lean process was launched after that probe. Earlier,
a brief duplicate split build was interrupted after a rejected cross-process
signal; this was a lane mistake, not an approved concurrency exception.

[inferred] The next attempt must use per-function kernel snapshots, then
bounded resolution/encoding/placement checks (the successful S3 pattern),
not a monolithic reduction even when checking only a success tag. Draft
snapshot/recipe sources are retained only in ignored `raw/s4homes/drafts/`;
they are unverified and are not proposed source changes. The replacement
monitor draft avoids detached groups and supports a stop file. No monitor
is installed as repository process apparatus.

[observed] One-hour and two-hour proof checkpoints were not reached before
this early mandatory memory stop. This is an **early-stop STATUS**, not a
claim of a one-hour reassessment at a fabricated timestamp.

- Closed: R2 `home_laws`; R5 `segment_prefix`, `finite_run` and headline
  assembly (the latter conditional on the explicit admitted rows).
- Open: R1 exact configured compilation; R3 all next transitions including
  calls/returns; R4 raw ingress and terminal completion.
- Reusable proved layer: configurable compiler checker/encoder/placement
  guarantees; wide load/store/initialization/store-safety laws; removal of
  unconditional HomeStorage, transport from S3 and across source memory;
  encoded prefix construction and finite-run assembly over the weaker relation.
- Revised remaining cost [inferred]: R1 60–100 lane-minutes with bounded
  evaluation; R3 180–300; R4 120–180; integration/rechecks 20–40.
  Total **6.3–10.3 lane-hours**, with generic transition/call work dominant.
- No accepted S4 artifact, word-refinement claim, official timing or new receipt.

[observed] Exact remaining `sorry` inventory, all outside S3's closure:
`Validator.Lower.FragmentV1.S4Homes.lexer_compiles`,
`Validator.Lower.FragmentV1.S4Homes.step_simulates`,
`Validator.Lower.FragmentV1.S4Homes.boundary_correct`, all in
`validator-s4homes/S4Homes/Attempt.lean`. `home_laws` has no admission.

## Verification and handoff

[observed] Commands below ran before relocation unless otherwise stated;
original module prefix is `Validator.Lower.FragmentV1.S4Homes`.
No default/full Lake build or final S3 audit was launched because the detached
probe could not be stopped and a second elaboration would violate serialization.
The sibling package's Lake dependency/import wiring has not been executed yet.
The original receipt/literal checker passed after relocation.

| Command | Result |
|---|---|
| `LEAN_NUM_THREADS=1 lake build Validator.Lower.FragmentV1.S4Homes.Compiler` | Pass, 488 jobs; generic checker/encoder/placement axiom sets standard three |
| `LEAN_NUM_THREADS=1 lake build Validator.Lower.FragmentV1.S4Homes.Export` | Pass, 551 jobs |
| `lake env lean --run Validator/Lower/FragmentV1/S4Homes/Export.lean` | Pass after building missing exporter dependency; 11,542 words / 46,168 bytes, persisted full equality |
| `lake build Validator.Lower.FragmentV1.S4Homes.Attempt` | Pass, 3,170 jobs; R5 assembly admission-free; headline explicitly contains `sorryAx` |
| `lake build Validator.Lower.FragmentV1.S4Homes.Homes` | Pass, 506 jobs; R2 closed, standard three axioms |
| `EXPERIMENT_ASM=.../raw/s4homes/compiler.s RUSTFLAGS='-C target-cpu=native' cargo build --release --manifest-path showcase/lexer/arm-d/experiments/Cargo.toml` | Pass; experimental adapter only |
| `node showcase/lexer/bench/same-spans.mjs .../raw/bins/arm-b .../raw/s4homes/compiler-lexer` | Pass, 310 dev files, zero differences/execution failures |
| Same command with `--input showcase/lexer/bench/raw/dev-accepted.cat` | Pass, 1 input, zero differences/failures |
| `.../raw/s4homes/compiler-lexer --goldens ladder/02-lexer/fixtures` | Pass, 32 projected goldens |
| `clang -c` on compiler/prototype assembly; independent Mach-O text extraction; `xcrun llvm-objdump --macho --disassemble --no-show-raw-insn` | Equal extent; exactly four intended instruction-width differences |
| `shasum -a 256 .../raw/s4homes/compiler.bin` | `650cbfbd6c967fe8af445653fd79959b78503bbc6c10f6a9ef59df9e1557252c` |
| `python3 -I showcase/lexer/arm-d/check_literal.py` (after relocation) | Pass with unchanged S3 receipt/image, 17,785 words / 71,140 bytes |
| `npm run check` | Pass, 22/22 cap regressions; issues pass; 127 LLP docs / 2,131 refs / 4,133 tracked files; zero errors, 6.23 s |
| `git diff --check`; separate new-file cap/whitespace/local-link checks | Pass; proposed Lean files below 1,500 lines |

[observed] Verification failures/retries: initial shell write used the wrong
working directory; first compiler build exposed accidentally duplicated
BuildState types (fixed by sharing original symbolic types); first exporter
run lacked a built dependency (targeted build fixed it); first split builds
found missing Structured import, reserved identifier `prefix`, and a missing
Lexer namespace (fixed). The final assembly passed. The monolithic compilation
success-tag attempt did not finish, and remains **unproved**, with no success
claim. `ps` and cross-process signals were denied by the sandbox. A verification
helper attempted Python 3.9's unavailable `tomllib`; the supported cap/link/
whitespace portion was rerun successfully without it.

[observed] Proposed files: this split plus `validator-s4homes/.gitignore`,
`lean-toolchain`, `lakefile.toml`, and seven Lean sources under `S4Homes/`:
`Symbolic`, `Statements`, `Compiler`, `Relation`, `Homes`, `Attempt`, `Export`.
All are untracked; no existing tracked source, frozen IR, S3 artifact or receipt
is modified. The orchestrator must stage and rerun caps; no index operation,
commit, remote command or subagent was used. Bulk evidence is ignored under raw.

[inferred] Decisions beyond the brief: independent sibling Lake package to
preserve the receipt; two Boolean lowering options; full-width indirect home
accesses (four-word variant); reuse BindingRel while dropping only unconditional
HomeStorage; use the compiler computation itself as the image, with a success
row ruling out its fallback; four substantive proof rows plus a proved finite-run
assembly. No performance or accepted-artifact claim is made.

[observed] End/handoff timestamp (`date -u` equivalent UTC clock): `2026-10-25T21:48:33Z`.
[observed] Last process sample at `2026-10-25T21:47:56Z`: detached Lean PID
50362 still present at **76.08 GiB RSS**; host termination remains necessary.
