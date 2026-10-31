# Helper identifier row — proved

[observed] The closed theorem is in `Proof.lean`:

```lean
theorem SDscan.Split.HelperIdent.proof : SDscan.Split.HelperIdentRow
```

[observed] The complete printed axiom set is **`propext`, `Classical.choice`,
`Quot.sound`**. See `raw/helper-final-axioms.log` and the successful proof build,
`raw/helper-proof-assembly3.log`. No `sorry`, added axiom, `native_decide` or
`bv_decide` occurs in the delivered Lean sources.

[observed] This proves the frozen complete-execution transfer at cut 0:
safety, fetch/decode, checked observation, external return, immutable bytes and
ABI use one actual target execution. No target completion or local cursor and
descriptor contract is assumed. No other row directory is imported. The frozen
statement, assembly and image are unchanged.

[inferred] Both exact helper bodies reach the same least identifier boundary.
The proof covers overlapping unaligned 16-byte reads, hyphen lookahead, LF
termination, 16-byte progress, the logical-limit clamp and the outside-limit
case. Actual source prefixes supply descriptor/capacity typing, initialized
homes, read/frame provenance and source permissions. The caller's actual
byte-at result and letter test derive its cursor's pre-EOF bound from the 64 LF
padding bytes. Dead private spills may differ. Checked liveness and shared
memory/initialization carry the result through the unchanged continuation.

[observed] Main proof boundaries are `all_local_equivalence`, `helper_call`,
`Contextual.gate_transfer`, `Contextual.trace_of_gate`, `proof_of_gate` and
`proof`. The first handles both scan guard cases; the second includes prologue,
result store and LR restore. The gate covers zero prefix, rejected byte and
accepted helper call. Trace and completion cover the remaining complete program.

[observed] Start: **2026-10-31T00:41:18Z**. The theorem was checked at
**2026-10-31T05:10:52Z**, **4 h 29 min 34 s** after start, before the
**2026-10-31T07:41:00Z** deadline. `date -u` was recorded at milestones.
Approximate entries preserve rounding in the earlier notes.

| Milestone | UTC | Time since previous milestone |
|---|---|---|
| Start and frozen interface inspection | 00:41:18 | — |
| Exact local source/target word pins | 00:45:52 | 4 min 34 s |
| Classifier, SHRN/extraction, least-boundary mask | 00:51:39 | 5 min 47 s |
| Two-load probe and lane-15 lookahead | 00:53:16 | 1 min 37 s |
| Word pins, framing, LF progress and local safety | 01:00:23 | 7 min 7 s |
| Complete safe vector loop and clamped least boundary | ~01:24 | ~24 min |
| Source store scope through cleanup, tuning and shape | 01:53:20 | ~29 min |
| Helper body composition and constant-home preservation | 01:57:29 | 4 min 9 s |
| Descriptor/return type interpretation and finite checks | 02:00:38 | 3 min 9 s |
| Source typing/read/frame monitors, byte-at safety, letter paths, liveness | ~03:03 | ~1 h 2 min |
| Scalar hyphen setup, byte-at call and saved-home preservation | 03:23:06 | ~20 min |
| Scalar loop, contextual simulation and complete helper call | 04:47:40 | 1 h 24 min 34 s |
| Whole-program completion with caller transfer remaining | 05:05:27 | 17 min 47 s |
| Closed requested theorem, standard axioms | 05:10:52 | 5 min 25 s |

[observed] Heaviest module attempt: the earlier concrete-state `GateZero.lean`
proof, **23.70 GB** process-tree peak, rejected for kernel recursion depth
(`raw/helper-caller-tools4.log`). Its revised abstract-state proof closed in a
**3.14 GB** invocation (`raw/helper-caller-tools5.log`). An earlier scalar-guard
attempt peaked at 23.69 GB before restructuring. The local image check peaked at
13.49 GB; the invocation checking `TerminalControl` peaked at 14.67 GB. The final
proof build took **9.4 s**, **3.25 GB**. Peaks are the guard's process-tree
readings. No memory stop occurred; the 32 GB limit was never raised. Upstream
modules were replayed from cache; no upstream rebuild was needed.

[observed] Required final validation, all through the memory guard:

| Check | Result | Time / peak | Log |
|---|---|---|---|
| `lake build` in `validator-dscan` | Pass | 2.1 s / 0.20 GB | `raw/helper-final-lake.log` |
| `lake env lean -M 30000 SDscan/Split/HelperIdent/Audit.lean` | Pass; standard axioms only | 1.7 s / 3.02 GB | `raw/helper-final-axioms.log` |
| `npm run check` | Pass; 22/22 regressions, 0 reference/metadata errors | 5.6 s / 0.06 GB | `raw/helper-final-npm.log` |
| `git diff --check` and `git diff --cached --check` | Pass | 1.0 s / 0.27 GB | `raw/helper-final-diff.log` |

[observed] The repository gate uses an isolated index/object directory under
`validator-dscan/raw/`, as documented in `SPLIT.md`. This exposes all new files
to tracked-file checks without changing the real Git index. Changes are confined
to this directory, with guard logs under `validator-dscan/raw/`. Frozen SHA-256
hashes still match:

- `Rows.lean`: `8b6f6707c5cb7f0e61019862733197f966cb9407b51af099e8d28cc5f75dce9a`.
- `Assembly.lean`: `8e37017311f88c980d4ed9233b118ad53a4b5cf92722331f3d99e7c3e37f9189`.

[observed] No commit, agent, network operation, clone, remote command or stash
was used. Governing LLPs remain Draft; foundation is empty. `llp-orient` and
`style` were read. No process apparatus or second tracker was added.

[inferred] Remaining estimate: **0 hours**. The requested proof and all required
validation are complete.

[observed] End: **2026-10-31T05:14:42Z**; total wall time **4:33:24**.
The real Git index hash is unchanged. Final whitespace validation covers both
working-tree edits and the isolated index containing all new files.
