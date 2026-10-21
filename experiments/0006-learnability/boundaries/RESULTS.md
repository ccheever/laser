# Boundary pilot checker results

[observed] Local validation on 2026-10-20 passed. `validation.json` records 18
case-level positive controls across six tasks and three arms, 47 independently
tabulated input/output fixtures per arm, 12 rejected plausible wrong programs,
and seven rejected malformed/type-invalid controls. These controls exercise the
grader. No model authoring or repair measurement is represented by those counts.

[observed] The installed Rust 1.94.0 arm64 toolchain produced all 21 expected
matrix outcomes. `rust-results.json` contains each source hash, actual command,
PID, exit status, timing, diagnostics, and runtime observation. Compiler
concurrency was one. Build files were temporary and removed after the run.

| Observed outcome | Count | Scope of evidence |
| --- | ---: | --- |
| Valid accepted, including unusual directions/zero/max | 9 | No rejection of these specified valid controls |
| Statically rejected | 3 | Unknown record field; cross-domain nominal ID; nominal unit mismatch |
| Dynamically rejected | 2 | Checked ingress rejects fractional seconds and wire overflow |
| Static mechanism accepts; independent behavior oracle detects error | 7 | Bare role swap, alias interchange, labeled role swap, wrong same-domain value, explicit rewrap, wrong scale, stale nominal token |

[observed] Named record fields accept `Transfer {from: to, to: from}` when both
values are `u32`. Nominal wrappers reject a `UserId`/`InvoiceId` interchange but
accept another `UserId`, and permit explicit rewrapping where constructors and
payloads are accessible. A nominal generation token alone does not establish
freshness. The seven wrong calls compiled and ran; their static mechanisms
left the behavioral error undetected. The independently specified expected
outputs detected those errors afterward. They were not dynamic type failures.

[observed] The Rust ingress conversion intentionally specifies **exact** whole
seconds, rejecting 1500 milliseconds. The model duration task instead specifies
ceiling seconds and accepts fractional seconds by rounding upward. These are
separate, explicit contracts; their outputs must not be pooled as one task.

[inferred] This supports the narrow rejection-boundary claims in LLP 0006.039.
It does not establish that labels or wrappers help model completion, that any
approach improves repair time, or that Laser compiles. The synthetic fixtures
do not establish product coverage, overhead, universal false-positive rates,
or absence of escaped defects outside the cases. Curated packets and explicit
boundary declarations cost manual work that has not been timed.

The suite is ready for parent-controlled source freezing and isolated model
trials. Freeze the exact prompts and Python sources before collecting results;
preserve every raw response and grade with the frozen source. Report model
results separately from this checker validation and matrix. Each arm currently
offers generation only, with no feedback or retrieval expansion.

<!-- @ref LLP 0006.037#measuring-local-reasoning-without-inventing-a-magic-score — separate retrieval and explicit-interface presentation -->
<!-- @ref LLP 0006.039#then-measure-actual-authoring-and-repair — checking is not agent success evidence -->
