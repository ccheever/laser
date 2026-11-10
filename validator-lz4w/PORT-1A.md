# LZ4 decode-once port

[observed] Work in progress on Studio A, branch `c1-port1a`, 2026-11-09/10.
Governing plan: LLP 0010.002 §2–3 and its stage-2 authorization.
The port builds successfully (`lake --no-cache build Lz4W`).

[observed] `Image.decodedWord` is one balanced numeric table of 250 instructions;
`decodedTable` is its derived list view, with no duplicate instruction literal.
`decoded_eq` checks the connection to the original words once in the kernel.
`table_eq` and `lookup_eq` derive list and bounded-lookup transport.
132 local facts and the two public image facts now use that bridge.
The families are E/L/O/P/R/S, Refusal, RFinal, TMachine, WMachine, XTrace,
and the whole-image decode, size, static, footprint and ABI facts.

[observed] `check_port.py` compares all 346 existing source definitions and 975
statement headers with main `fc016771110e239029adb1851521ba1087bb3282`.
It also compares 1,720 exact Lean descriptors: all 134 ported statement types,
the headline type, and their transitive definition closure (proof bodies excluded).
Baseline descriptor SHA-256: `5dd8e179a0faf8a7c238b68fa548a2ed9526e04200120d8b2264e3089a55f5e8`.
The full frozen Statement, Headline, Abstract and Split files are unchanged;
all validator/specification dependencies, including Refines, are unchanged.
The headline audit traverses proof bodies and requires exactly
`propext`, `Classical.choice`, `Quot.sound`.

[observed] The original package has `check_image.py`, Axioms and the frozen
source files, but no registered audit/literal receipt or StatementPins module.
This port adds package-local statement pins and a generated port receipt.
The existing scratch `CheckCost.Lz4.Audit` passed all 263 pairs with its LZ4
imports (`python3 validator-lz4w/check_port.py --scratch-audit`, under the lock).

[inferred] Reviewer first checks: `Image.decoded_eq`, the two derived transport
lemmas, the untouched `instructions` definition, and exact statement pins.
`check_image.py --generate` exports untrusted candidates, then Lean checks them;
compiled export contributes no proof.

[observed] All numbers are unofficial, on shared Studio A; GB = 10^9 bytes.
Clean package builds used warm dependencies and one Lake worker:

| Build | Wall s | Total peak GB | Start load (1/5/15 min) |
|---|---:|---:|---|
| Baseline | 380.035 | 3.715 | 1.87 / 2.69 / 3.45 |
| Ported | 247.089 | 3.741 | 2.61 / 3.10 / 3.42 |

[observed] Both receipts are refreshed by `check_port.py --write-receipt`.
[observed] Family repetition 1: kernel 104.450055 → 3.466783 s, with total
peaks 2.524 → 2.525 GB and start loads 6.93/9.69/7.01 → 3.52/7.60/6.52.
The selection charges 137 baseline / 146 ported additions, including the entire
Image module and its three generated equation helpers.
[observed] Further family repetitions, T1 and T2 are in progress; no T1 verdict yet.
The bounded ledger is `measurements-port1a.json`; raw runs are in `raw/port1a/`.
