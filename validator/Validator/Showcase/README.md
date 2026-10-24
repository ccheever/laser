# S1 hot-step fragment and byte-spec proof

[observed] `IdentStep.correct` proves, for every `m` and `a` satisfying
`Spec.Contract m a`, `IdentStep.run m a = some (Spec.step m a)`.
The equality includes termination with fuel `n + 2`, the cursor, the
ident-token flag, and the entire `Validator.Mem` function. `IdentStep.frame`
proves that every byte outside the output record is preserved.

[observed] The entry contract includes 64 newline padding bytes, the size
limit, `p < n`, source/output disjointness including padding, and no address
wrap. `line` has type `BitVec 32`; `lineStart ≤ p` explicitly states the
ordinary well-formed line-state invariant. `Spec.padded_load_bound` covers
all 17 bytes at any cursor at most `n`; `Spec.column_bound` proves the
24-bit column bound. The interpreter uses total memory, without an access
trace: the main theorem is functional equivalence, not a separate traced
memory-access safety theorem.

[observed] The spec imports only `Validator.Core`. Its byte predicates match
[the lexer SPEC](../../../ladder/02-lexer/SPEC.md), Tokens/Identifier, and
[the fresh Rust arm](../../../ladder/02-lexer/rust/src/lib.rs), `ident_end`
and `tokenize_all`: space and tab skipping, ASCII letter/underscore entry,
and letters/digits/underscore/hyphen-followed-by-letter continuation.
The record has two little-endian u64 words encoding start/end and
line/col_kind; no identifier exception to the end_col projection arises.

[inferred] Choices for the lowering lane:

- `XReg` and `VReg` are finite banks of 24 u64 and 24 v128 locals. The step
  uses scalar locals 0..12 and vector locals 0..6 and 8..15; the ABI is beside
  `IdentStep.initial`. These are fragment locals, not an Apple ABI promise.
- Operands are registers or 12-bit immediates. `movWide` explicitly denotes
  MOVZ of a 16-bit value shifted by 0/16/32/48. Logical immediates may use
  MOVZ plus the register operation. `dup` broadcasts a scalar's low byte;
  `splat` is an immediate MOVI. Reserve a scratch vector for SHRN+FMOV and
  a scratch scalar for immediate materialization when needed.
- Each loop body classifies 16 bytes using comparisons and ASCII case fold;
  TBL is available but unused in this variant. Identifier lookahead uses a
  second 16-byte load at cursor+1. Constants are hoisted before both loops.
- SHRN has its exact alternating high/low nibble semantics, not an abstract
  arbitrary-byte gather. Comparison results are 00/FF, giving four identical
  mask bits per byte. Boundary distance is CTZ(mask) >> 2; a zero mask gives 16.
- `exec` is fuel-indexed big-step: only true while unfoldings consume fuel.
  Exhaustion returns `none`. `while_rule` is reusable; `scanning_correct`
  adds the step's cursor/distance register invariant and a decreasing rank.
- The output uses two u64 stores. There are no runtime calls or allocations.

[observed] `#print axioms` for `correct`, `frame`, `vector_distance`, and
`while_rule` reports only `propext`, `Classical.choice`, and `Quot.sound`.
The four 256-byte classifier identities use ordinary kernel `decide`.
This Lean version's default `bv_decide` introduced native-evaluation axioms
in an early draft; all such proofs and the tactic import were removed.

[observed] Physical Lean lines, including comments, split into reusable layer
investment (421), this step's proof obligations (454), spec/program (154),
and executable/import wrapper (79): 1,108 total. The reusable files are
`Fragment` (158), `FragmentLemmas` (38), `LaneLemmas` (150), `MemoryLemmas`
(22), `ScanLemmas` (53). Step obligations are `ClassifierProof` (57),
`BodyProof` (109), `DistanceProof` (38), `LoopProof` (92), `SpecLemmas` (52),
`StepProof` (106). `Spec` is 73, `IdentStep` 81, `Check` 71, and
`Validator/Showcase.lean` 8.

[observed] The difficult reusable lemma was `vector_distance`: connecting
literal SHRN nibble selection to the first set bit and handling mask zero.
The difficult step obligation was symbolic execution of the scalar entry
test: numerals at Fin/BitVec types needed explicit normalization before
byte identities matched. The loop rank counts the final boundary-checking
iteration even when it advances zero bytes.

[observed] `lake exe showcase-check` passed 24,659 cases and 15,085,232 arena
byte comparisons (seed `0x51cafe`), including all byte values, every tail
offset, hyphens at block ends, long identifiers/whitespace, random cursors,
and varied line/line-start state. `/usr/bin/time -p` reported 80.86 s including
the executable rebuild. This is asynchronous evidence, not a blocking gate.

[observed] Milestones (UTC, 2026-10-24, from `date -u`): start 17:48:29;
fragment compiled 17:50:43; spec/step compiled 17:51:50; first differential
pass recorded 17:53:46; native-free proof and frame checked 18:05:47;
final IR differential pass 18:07:29. A clean build of the entire Showcase
proof dependency tree, with Core cached and Check excluded, took 6.29 s
(`lake build Validator.Showcase.StepProof`, completed 18:09:05). Cleaning
only the ten proof/lemma modules, retaining Fragment/Spec/IdentStep and Core
caches, then running the same target took **5.60 s** (completed 18:10:18).
`lake build` subsequently passed, and all four axiom checks still listed
only the three standard Lean axioms (18:10:54).

[observed] Orientation: foundation is empty; LLP 0000 and the governing
[LLP 0002.003](../../../llp/0002.003-validated-native-backend.rfc.md) are
Draft/current. This work implements its §3.2 and the fragment/spec part of
S1 (§4), under the assigned lane scope. `Validator.Core` was not changed;
`Validator.Arm64` was not touched. No dependencies or blocking checks were
added. No LLP status changes or skill hand-off are needed.

[inferred] The next lane must prove refinement of the hand-lowered Arm64
words to this IR, with hardware conformance, and S1 later requires a second
variant. This artifact makes neither machine-code nor speed claims.

[observed] Final repository verification: `npm run check` passed in 3.84 s
(22/22 caps tests; issue formatting passed; 127 LLP docs / 475 references,
zero reference/metadata errors). `git diff --check` passed. The repository
gate inspects tracked files; this lane intentionally did not stage or commit
new files, so the orchestrator must rerun it after staging these artifacts.
