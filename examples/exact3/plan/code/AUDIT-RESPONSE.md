# Plan code audit response

The independent Linux review at `95645d51d` confirmed the four code
rows at rung 3. The changes below cover the code group only. The
[coverage table](coverage.csv) records 1,014 Rust lines. No rung 4
or adoption is claimed.

## F-C1 · Self-targeting jump

The production validator already rejected the input. Its test allowed
`jump.target <= jump.pc` to change to `jump.target < jump.pc`.
I reproduced that mutation before changing the vectors. The three
focused tests passed with the fault present.

[The Rust harness](oracle/vectors.rs) now includes
`[29, 10, 0, 0, 0, 29, 5, 0, 0, 0, 40]`. The first jump makes byte
5 a known boundary. The second jump still has to go forward. The
unmodified Rust oracle gave these answers for the second jump.

| Target | Result |
| --- | --- |
| 4 | BadJump at pc 5, target 4 |
| 5 | BadJump at pc 5, target 5 |
| 6 | BadJump at pc 5, target 6 |
| 10 | Accepted |

The new [checks](oracle/vectors/checks.bin) and
[steps](oracle/vectors/steps.bin) passed on the unchanged implementation.
With c1 reintroduced, one of the three focused tests failed. The named
[mutation list](oracle/mutations.tsv) now requires that failure in
`test_plan_code_checks`. The four bodies also run through the runtime
adapter. The audit's c11 is equivalent. A u32 writer length widened to
u64 before adding one cannot overflow, so checked and wrapping addition
agree.

## F-C2 · Scope of the generated validator

The [README](README.md) and check_code.rs row now limit completeness
to the pinned schema. K compiles the ordered schema into 61 descriptors.
The check compares those 854 bytes with the committed K layout, and
the Cargo build repeats the comparison with the actual schema. The
runtime K validator handles decoding, operand errors and control flow.

The fixed [adapter template](oracle/adapter/validate.inc) binds six
lengths at slots 0, 6, 7, 8, 9 and 60, identifies resource_pages at
59 and names the enum Stdlib. The K assembler and validator bind opcode
ordinals. The descriptor comparison and exhaustive pinned opcode replay
do not establish support for an edited schema.

## F-C3 · Assembler diagnostics

The asm.rs row and README record that the adapter uses different panic
messages and Debug output. The original exposes writer, label and patch
state. The adapter shows the position and keeps the K owner's storage
private. The [session probe](oracle/owner.rs) checks refusal, position,
retry and output. The [runtime tests](oracle/audit.rs) exercise invalid
operands and labels against stock and overlay. They require the panic,
without requiring identical diagnostic text.

## F-E1 · Reproducible evidence

The archived run at `0085000bf` uses the shared sources from
`d45a2a5d3`. Since the original receipt the lead added one pool helper
and three writer helpers, including `plan_writer_word_within` after
the audited revision. [Evidence](evidence.json) now records the shared
source hashes, toolchain identity, binary digest and fresh Lean counts.

| Native build | Approved | Total | Runtime checks |
| --- | ---: | ---: | ---: |
| Ordinary library | 441 | 615 | 174 |
| Owner | 675 | 1,030 | 355 |

The default check invokes [the sweep](oracle/sweep.py) on every
implementation file, including the vendor snapshot. Each unchanged
control must pass in a copy. Each copy joins its local implementation
with the lead's sources and replays committed vectors. The check
compares fresh counts with [the table](mutation-results.tsv), compares
survivors by file, line and edit with [the reasons](mutation-survivors.tsv)
and rejects timeouts. It records commands, exits and counts. Raw logs
and TSVs stay under the run's scratch directory.

The Rust link step now uses only rlibs reported by the pinned Cargo
invocation. An initial run mixed Cargo progress with the JSON stream
and failed to parse it. The rerun separates stderr from the messages.
The K-only build runs with RUST_TREE unset.

## Ownership of other findings

F-S1 through F-S4 belong to schema. F-T1 and F-T2 belong to texts.
The aggregate ledger belongs to the lead. Its four duplicate code rows
and old counts were reported to the lead in the lane's BLOCKERS.md.
The code ledger contains one row per assigned production file.

The [fresh sweep](mutation-results.tsv) matches the committed counts
on all 12 files. Of 400 seeded changes, 367 were refused, all 33
survivors matched their recorded reasons and none timed out. The
decoder probe now runs the empty-list case first, so the bad search
boundary fails before a later test can loop. All 72 named changes
failed their intended tests, including c1 on all three arms.

The archive passed the K-only build and the full check on macOS arm64.
All 63 archived group files retained their original hashes. All 23 K
tests passed on three arms and 733 Wasm steps matched. Stock and
overlay each passed 164 exact-plan tests with three unchanged ignores,
28 exact-plan-analysis tests and two separate audit tests covering
panic behavior and 15 identical runtime streams. The independent Linux
result predates these changes.
