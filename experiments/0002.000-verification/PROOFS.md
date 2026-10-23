# Codec proof routes

[observed] `codec_proofs.py` consumes the bridge's typed JSON term and checks its
source SHA256 before constructing either arm. It does not prove that the bridge
translated that source correctly. The experiment is solver-trusted Z3 4.15.3,
installed as pinned package `z3-solver==4.15.3.0` in an isolated temporary venv
(installation wall time reported by the root runner: 5.602 seconds). No Lean,
kernel checking, proof certificate, remote solver, or production integration is
involved. Exact compressed SMT2 query inputs are retained beside each report;
they are reproducibility artifacts, not certificates.

[observed] Both arms reconstruct `encode.shift`, `encode.byte`, `encode.emit`,
`decode.high`, `decode.init`, and `decode.step` from the current IR. Both execute
all eight encoder iterations and all seven decoder reconstruction iterations.
The source cursor is normalized to the eight payload positions after checking
its fixed increments; the general buffer/cursor wrapper is outside the claims.
No proof is reused across a changed source hash. The same seed, timeout,
solver version, input domains, tag 2, and goal statements apply to paired arms.

[observed] The Int arm interprets arithmetic right shift as floor division by a
constant power of two; `x & 255` as nonnegative `x mod 256`; and byte `x ^ 128` as
`x+128` below 128 and `x-128` otherwise. Only these restricted bit operations are
accepted. Every xor lowering carries a separately proved byte-domain guard.
These primitive interpretations are trusted semantic correspondence, not a
proved theorem about the Rust evaluator. Explicit *proved* arithmetic lemmas
cover fixed-base decomposition, eight-digit reconstruction, the source decoder's
weighted value, the source encoder's biased value, and positional ordering.
Only successful lemmas can satisfy a downstream query dependency. Lemma
premises and SMT2 formulas are preserved in the query artifacts.

[observed] The BV arm uses 64-bit signed vectors for source integer values and
zero-extended byte values. For every source `+`, `-`, or `*`, it additionally
computes a signed 128-bit result and proves the actual source type's range
before narrowing. In particular, each decoder multiplication is checked before
its addition. Casts, shift counts, and bit-operation result ranges are checked.
The source type table determines bounds: i64 is the usual signed 64-bit range;
u8 is 0..255; i53 is **−(2^53−1)..(2^53−1)**, with shift width 54; size is
0..2^53−1, with shift width 53. Sources: `crates/laser-sema/src/types.rs`'s
`IntKind::range`, `crates/laser-pilot/src/numbers.rs`'s `checked`/`integer`, and
`crates/laser-pilot/src/eval/expr.rs`'s cast evaluation. Intermediate BV wrapping
cannot establish a goal without the separate successful overflow queries.

[observed] G01 checks each source byte against the big-endian digits of n+2^63,
including byte casts and all encoder checks. G02 checks every signed prefix for
all eight-byte payloads and every actual decoder intermediate. G03 checks the
complete source encode/decode composition and its checked-operation guards.
G04 checks signed less-than iff lexicographic source bytes, with exact tag 2.
Tag 2 is common to both keys, so including it does not change their ordering.
G03 depends on G01–G02; G04 depends on G01 and the route's ordering facts. These
are four related claims about one codec, not four independent consumers.

[observed] The held-out `reuse.synthetic-min` is a hand-modeled helper mechanics
test. Its only comparator premise is the call-level law `key(m)<key(n) iff m<n`,
instantiated only after this run's source-bound G04 succeeds. Its query contains
no codec implementation terms. It establishes no production reuse count or
product break-even point.

[observed] Initial development attempt 1 failed before solving any query due to
a Python `CheckSatResult` dictionary-key error; the report remains in
`raw/proofs-development-1.json`. Attempt 2 proved all goals, but used an
incorrectly narrow i53 model and replayed the body in the synthetic helper; its
metrics are not the final equivalent comparison. Attempt 3 corrected both,
added typed result checks for bit operations, and proved G01–G04 and the
synthetic helper in both arms. Its arithmetic wall time was 1.761356 s and BV
wall time 0.213293458 s; combined recheck wall was 1.975144208 s, process CPU
1.658525 s, peak RSS 62,799,872 bytes. The compressed exact query artifact was
14,493 bytes. These are initial development observations, not the randomized
maintenance-trial summary. The root runner records the baseline seeds,
maintenance variants, controls, and setup/repair costs separately.

[observed] Independent review found that the initial consumer accepted a changed
`required_remaining`/`<9` check and could misinterpret literal payload indices or
numeric uses of the absolute source offset. Review fix round 1 now rejects a
remaining-length check other than exactly `input.len()-offset < 8`, rejects all
noncanonical kernel indices, and permits `offset`/`input` only together as
`input[offset]` within decoder kernel expressions. These checks run before
solving; the evaluator also rejects such terms if called directly. The solver
package pin 4.15.3.0 and loaded library version 4.15.3 are now enforced.
`raw/review-fix-controls.json` records 12 passing boundary/version/concrete
regressions. `raw/proofs-review-fix-1.json` proves the unchanged original
G01–G04 in both arms in 1.008251 seconds combined. Earlier positive reports are
retained as pre-review evidence; final comparison must rerun the actual batch
with this fixed consumer and bridge, rather than relabel those reports.

[inferred] This is conditional evidence for the selected value kernel. It does
not establish source-bridge correctness, memory safety, buffer frames,
allocation behavior, malformed/truncated input handling, whole-decoder behavior,
compiler/backend correctness, lifecycle properties, or cheaper verification in
general. Unsupported terms, stale source bindings, counterexamples, unknowns,
and dependency failures remain explicit in reports. Per-query search defaults
to 5 seconds and is capped by the CLI at 30 seconds; no unknown is counted as a
proof. Human annotation/review effort and initial authoring CPU were not
reliably timed, so solver latency cannot be presented as total engineering-cost
savings.
