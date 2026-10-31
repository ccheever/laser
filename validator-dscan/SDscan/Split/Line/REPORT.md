# Line row report — deadline handoff; LineRow open

[observed] Lane `sc-dscan-line` started at **2026-10-31T00:41:22Z**.
The deadline is **2026-10-31T07:41Z**. The requested whole-caller theorem
`SDscan.Split.Line.proof : SDscan.Split.LineRow` remains open. No declaration
with that name has been admitted or postulated.

[observed] All additions are under `SDscan/Split/Line/`; development logs are
under `validator-dscan/raw/line/`. No existing tracked file has been changed.
No commit, stash, clone, agent, network access or remote command was used.

## Checked work

[observed] `SDscan.Split.Line.entry_execution`
in `Entry.lean`. It gives one actual encoded local execution from word 76,
through the descriptor load and MOVI at 4360–4361, all vector iterations,
and the exact continuation at word 84. The same instruction list/fuel/final
state satisfies decoding, data safety, code-PC validity, full reserved-state
framing, unchanged memory and initialized ghosts, least-LF cursor and PC.
Its explicit local assumptions include the real descriptor, cursor and n,
source padding, descriptor-home permission and placement.

[observed] `pair_at_line` in `Pair.lean` identifies the scalar segment as a
prefix of the actual predecessor completion, constructs the target local
execution, and proves agreement of the demanded live values at word 84.
It is a local transfer under contextual assumptions, not `LineRow`.

[observed] `source_prefix_base` and `source_prefix_padding` apply to actual
safe, fetched predecessor prefixes, without importing another dscan row.
`source_head` recovers each real source instruction even though the source
has zero holes. The finite source instruction reserved-state checks cover
all 4,423 prefix positions; none claims that a zero word decodes.

[observed] The checked live-demand certificate covers all 4,423 positions
and confirms that x0, x1, x8, flags, v0 and v1 are dead at word 84. Its RET
successors are the actual static call continuations plus external completion;
dynamic saved-return provenance is still needed to use those edges universally.
The generic scalar, vector, branch, address, memory and ghost transport lemmas
are kernel checked as well.

[observed] Printed axioms for completed main local theorems are subsets of
`propext`, `Classical.choice`, `Quot.sound`. No `sorry`, added axiom,
`native_decide` or SAT decision oracle has been used in a completed proof.
Untrusted elaborators only propose literal finite data; kernel checks pin it.

[observed] `proof_of_source_provenance` in `Conditional.lean` is a closed conditional theorem
whose conclusion is the frozen `LineRow`. Its explicit premise is
`∀ run trace, SourceProvenance run trace`. It assembles a single actual target
path with observation, ABI, memory safety, fetch safety, placement, immutable
bytes, normal return and all prefix framing. Its printed axioms are exactly
`propext`, `Classical.choice`, `Quot.sound`. It is not the requested closed
`SDscan.Split.Line.proof`.

[observed] The cursor monitor now derives x13 ≤ x9 from the checked root
guard and backedge under actual source CFG edges. The finite exact-value
monitor derives the source descriptor and n under protected-home evidence.
The saved-link monitor recovers actual return origins under saved-slot store
footprints. These remove cursor/return/value assumptions from the local scan
contract; source memory provenance remains open.

[observed] An intermediate repository gate passed with all additions staged
only in an isolated index: 22/22 caps regressions, issue formatting, 130 LLP
documents / 8,162 references, no errors or unchecked references
(`raw/line/npm-precheck.log`, 5.4 s guarded, 0.06 GB peak).

[observed] `Startup.source_line_contract` derives the real descriptor, n and
cursor bound from an actual before-3 prefix whose PCs remain in the initial
block until word 76. `Startup.boundary_line` uses that contract to replace the
first scalar LF segment with one real decoded, safe, fetched NEON path to 84.
The PC-window premise restricts the prefix to startup; it is not a global
memory-provenance assumption. Later root visits remain open.

[observed] `Startup.reached` removes that window premise for every admitted
run with `n > 0`. `Startup.first_line` constructs an actual target path from
entry through startup and the first NEON LF scan to word 84, with decoding,
safe accesses, code-PC validity, reserved-state preservation and the live
boundary relation. It has no global source-provenance premise. Its axioms are
exactly `propext`, `Classical.choice`, `Quot.sound`.

[observed] `Empty.completion` closes the complete frozen target completion
for every admitted run with `n = 0`. It mirrors the actual startup/exit
corridor against an independently reconstructed scalar baseline, inherits
its protected indirect-store addresses, recovers the exact external LR,
and constructs the whole safe decoded target path with observation and ABI.
Its axioms are exactly `propext`, `Classical.choice`, `Quot.sound`.

[observed] `Prior.completion_of_path` closes the whole line completion for
actual before-3 paths that execute only scalar-baseline common words.
`Prior.completion_or_obstruction` gives an unconditional alternative for every
Run and actual source trace: target completion, or the first unbridged entry
is exactly **1832, 3361 or 3669**, with an actual matching scalar prefix,
memory relation and saved-return origins. Its finite reachability certificate
was kernel checked in ten bounded regions; it is not a postulated path fact.

[observed] `Prior.source_line_contract` and `Prior.boundary_line` recover and
replace every LF caller before such an entry, including repeated root visits.
Their only prefix restriction is the checked common-word path; they assume
no global read/store provenance. These results have standard axioms only.

[observed] `Prior.descriptor` and `Prior.capacity` recover initialized source
and n+64 descriptor homes at both preceding scanner families from actual
scalar-matched prefix memory and initialized ghosts. The scalar-only descriptor
monitor was adapted locally from 18 selected proof modules and its data in the
concurrent `sc-dscan-helper` worktree; no other `SDscan.Split.<Row>` directory
is imported. The copied proposal's SHA-256 is
`0971caf7af288747197a2a59d22fb86de639744ca628bba735587ec706fa891b`.
The stronger scalar indirect-store classification was independently proved
here from the earlier compiler witnesses. These descriptor facts do not supply
the missing cursor bounds or continuation bridge after a preceding scan.

[observed] `Prior.Sentinel.actual_letter_bound` and
`actual_quote_next_bound` derive logical bounds from accepted guarded byte-at
results and the real source padding. Their tested-result premises still need
to be connected to every reached caller; the failed coarse numeric proposal
was not promoted into an assumption or a theorem.

[observed] `Prior.completion_or_first_scan_exit` advances the source-side
alternative through the actual first preceding native scan. It exits to
1889, 3446, 3677 or 3719, preserves all memory and initialized ghosts, and
retains all canonical descriptor-home types. This is a precise boundary of
the current prefix proof, not a refutation of `LineRow`.

[observed] `Prior.Returns.source_at` kernel-checks a refined call-origin
monitor through actual BL, LR spills, reloads and returns. It retains the
explicit `SourceLinkScope` premise. `old_inline_unreachable` excludes word
3407 under that premise. The initial all-PC candidate failed because it
propagated a call origin from an unreachable old scalar BL; the repaired
checker requires a nonempty incoming mask. All 70 repaired chunks passed.

[observed] `Prior.Private.joins_demand` pins the private-word demand mask at
1889, 3446, 3677 and 3719 to **167771904 (0x9ffff00)**. The proposed zero mask
was false. Twelve skipped helper/byte-at cells are absent from this demand,
but 18 inline spill cells remain. This is a checked static demand certificate,
not a semantic claim that arbitrary private cells can be forgotten. A diagnostic
path exposed a mismatched byte-at return (call 190 returning to 3248), showing
why the context-insensitive return graph still overapproximates execution.
It is not an actual execution or a counterexample to `LineRow`.

[observed] `Prior.ByteAt.actual_matched_return` constructs the unchanged
byte-at callee as a prefix of any actual source completion entering word 1267.
It proves decoding, safety, real code PCs and return to that invocation's own
incoming LR, without a global saved-slot premise. Its literal 15 words are
pinned independently to both line images; separate pieces prove the unsigned
guard, zero/load arms, result word and LR reload.

[observed] `Prior.ByteAt.caller_letter_bound` and `caller_quote_next_bound`
now derive logical cursor bounds from actual callee results before the first
unbridged scan. Their common-prefix premise supplies the independently checked
scalar descriptor monitor; safe callee loads supply home initialization, and
source/frame separation discharges the LR-spill exclusion. Neither theorem
assumes the descriptor values or a numeric cursor bound. Their accepted-result
premises must still be connected through the remaining caller instructions to
the scanner entries. These results and the matched return use standard axioms.
The byte-at proof family was adapted locally from selected concurrent helper-lane
At modules, then extended and checked here; no other dscan row is imported.

## Current obstacle

[observed] The whole unchanged-code replay, local line macro, observation and
ABI assembly are complete under `IndirectProvenance`. It asks for actual
indirect read byte domains and indirect store protection. Direct frame accesses
are discharged by the finite frame certificate.

[observed] `line_contract_of_stores` derives the actual root descriptor,
length and cursor at word 76 from protected source stores alone. The read
premise is not needed by that monitor. `root_byte_domain` additionally proves
that the source LF byte load at word 79 reads the real padded source.

[observed] `Baseline.witness` reconstructs an admitted scalar shaped Run from
any frozen line Run through the four overlays. `Baseline.shaped_domain` and
`Baseline.shaped_stores` prove actual baseline prefix memory domains and store
protection. The nine original address-taken cells exclude both root homes and
all saved links (`Baseline.borrowed_protected`). Canonical pool matches prove
that every baseline read domain is initially shared by the line images.

[observed] `proof_of_baseline_bridge` concludes the frozen `LineRow` with an
explicit open premise. `BaselineBridge` in `BaselineBridge.lean` requires each
actual before-3 indirect store to match an actual scalar-baseline store address;
each indirect read must match a baseline read or have a bounded padded-source
address. The requested closed `Line.proof` has not been derived.

[inferred] The attempted bridge needs a source-prefix simulation through
both preceding identifier sites and the ordinary-quote substitution, including
private temporary stores skipped by those substitutions. A source-only pointer/region invariant could be an alternative to that simulation.
A final `Refines` theorem alone does not expose such prefix facts. No other dscan row is imported.
Locally available other-lane proof statements and the existing shape/tune
prefix adapters were read as references; every added proof is checked under
this directory's namespace and imports.

[observed] `SafetyGap.lean` kernel-checks a diagnostic surrogate state with
`PrefixFacts`, a valid code PC and a permitted initialized byte load whose
address is not initially shared. The surrogate is explicitly not asserted to
be reachable. This refutes a proposed inference from permission/prefix-local
facts alone; it is **not** a counterexample to the frozen `LineRow`.

## Measurements

[observed] UTC checkpoints were recorded with `date -u` in the tool transcript.
These are checkpoints by which the listed result had compiled.

| Checkpoint | UTC | Elapsed from start |
|---|---|---|
| Start | 00:41:22 | 0 |
| LF mask and first-hit lemmas | 00:45:02 | 3m 40s |
| Exact local effects and reserved state | 00:59:02 | 17m 40s |
| Repeated vector loop result | 01:00:40 | 19m 18s |
| Scalar loop and visit induction | 01:04:29 | 23m 07s |
| Actual gap fetch and code-PC checks | 01:08:39 | 27m 17s |
| Full word-76 local execution | 01:31:22 | 50m 00s |
| Actual scalar-prefix replacement and live join | 01:38:54 | 57m 32s |
| Unchanged instruction transport | 01:58:23 | 1h 17m 01s |
| Descriptor initialization and root-value certificates | 02:14:13 | 1h 32m 51s |
| Scalar/NEON GP summary soundness | 02:29:12 | 1h 47m 50s |
| Cursor monitor and unchanged fetch | 02:48:52 | 2h 07m 30s |
| Whole conditional completion | 03:03:24 | 2h 22m 02s |
| Saved-return monitor from store footprints | 03:12:34 | 2h 31m 12s |
| Intermediate repository gate | 03:16:56 | 2h 35m 34s |
| Whole row conditional on indirect footprints | 03:23:28 | 2h 42m 06s |
| Root byte read from protected stores | 03:38:00 | 2h 56m 38s |
| Kernel diagnostic separating safety and read domains | 03:44:50 | 3h 03m 28s |
| Independent admitted scalar baseline | 03:47:56 | 3h 06m 34s |
| Baseline target prefix read domains | 03:54:03 | 3h 12m 41s |
| Baseline target stores and shared byte domains | 04:06:30 | 3h 25m 08s |
| Whole row conditional on a baseline prefix bridge | 04:08:21 | 3h 27m 59s |
| Root read removed from the open bridge | 04:12:33 | 3h 31m 11s |
| First startup caller and local transfer | 04:41:46 | 4h 00m 24s |
| Unconditional startup and first LF path for nonempty inputs | 04:54:39 | 4h 13m 17s |
| Complete empty-input target completion | 05:10:10 | 4h 28m 48s |
| Complete common-word path transfer | 05:18:42 | 4h 37m 20s |
| Exact first prior-scan obstruction and repeated LF callers | 05:34:36 | 4h 53m 14s |
| Canonical first-scan descriptor homes | 05:40:49 | 4h 59m 27s |
| Sentinel bounds and actual read-only scan exits | 06:04:52 | 5h 23m 30s |
| Actual first native scan exit with canonical homes | 06:08:05 | 5h 26m 43s |
| Refined actual LR-origin monitor | 06:41:24 | 6h 00m 02s |
| Exact private demand and nonzero inline obstruction | 06:48:27 | 6h 07m 05s |
| Byte-at literal result/return summaries | 06:49:33 | 6h 08m 11s |
| Actual matched byte-at prefix and return | 06:55:09 | 6h 13m 47s |
| Safe argument initialization and accepted-letter bound | 07:00:29 | 6h 19m 07s |
| Accepted letter/quote bounds and complete proof umbrella | 07:03:18 | 6h 21m 56s |
| Required default build | 07:04:45 | 6h 23m 23s |
| Requested headline axiom audit | 07:05:39 | 6h 24m 17s |
| Chunked reachability and all dependent proofs rebuilt | 07:24:26 | 6h 43m 04s |
| Standalone chunked G09 peak measurement | 07:26:04 | 6h 44m 42s |
| Refreshed default build | 07:28:17 | 6h 46m 55s |
| Refreshed requested axiom audit | 07:29:11 | 6h 47m 49s |
| Refreshed repository gate and source audit | 07:32:31 | 6h 51m 09s |
| Frozen hashes and final file fence verified | 07:35:05 | 6h 53m 43s |

[observed] The root-value certificate build reached **5.08 GB peak**, in
the root-value certificate builds
(`raw/line/root-checks-01.log`, `raw/line/local-strengthened-01.log`). A
sequential standalone measurement of all ten root-certificate modules found
**RootChecks/G07.lean: 26.9 s / 5.01 GB**, the largest measured successful
module among those ten (`raw/line/module-peaks/measurements.log`; guard stdout
is preserved in the tool transcript). A later standalone check measured
**Prior/ReachChecks/G09.lean: 133.4 s / 13.22 GB**, the historical heaviest
measured completed module (`raw/line/module-peaks/prior-reach-g09.log`). The
complete first-obstacle build took 927.7 s / 13.31 GB; all ten region modules
passed, followed by a small failed wrapper lemma, which was then repaired.
The
intentional dependent-certificate rebuild after strengthening local path
witnesses took 626.6 s, including own-module rechecks; no pre-existing upstream
module was rebuilt. The largest failed development attempt
reported **15.34 GB** in `Frame.lean`, below the 32 GB limit
(`raw/line/frame-03.log`, failed formulation 03).
No memory stop has occurred. Several unsuccessful large simplifier proofs
were replaced by small semantic update lemmas.

[observed] One guarded Lake invocation was accidentally launched from the
repository root. It exited immediately for lack of a Lake configuration;
it compiled no Lean module. Subsequent invocations ran in `validator-dscan/`.
The misplaced temporary log was removed.

[observed] One polling mistake briefly overlapped two guarded invocations at
03:59Z; they exited at 3.21 GB and 3.11 GB peaks, respectively. Sequential
execution was restored immediately. All Lean and Lake invocations used the
required guard; its memory ceiling was not raised.

[inferred] Remaining proof work is the before-3/baseline prefix bridge,
rather than endpoint or local NEON semantics. The bridge may require
**6–12 additional lane-hours** unless reusable prefix facts become available;
this is not a claim that the current box will suffice.

[observed] A guarded default `lake build` passed at 04:21Z (4.4 s / 0.20 GB),
and the explicit `SDscan.Split.Line.Proof` umbrella build passed again at
04:41Z (22.8 s / 3.12 GB). The requested headline audit was run through
`lake env lean -M 30000`; it failed honestly with `Unknown constant
SDscan.Split.Line.proof` (`raw/line/requested-axioms-precheck.log`). The
completed local and conditional proofs' audits pass with standard axioms.
The final refreshed gate and end timestamp are recorded below.

[observed] The required default `lake build` passed again at 07:04Z
(2.4 s / 0.20 GB), and `lake build SDscan.Split.Line.Proof` passed with the
new byte-at and return certificates (5.3 s / 3.13 GB). The requested final
`lake env lean -M 30000` audit ran at 07:05Z (1.6 s / 3.00 GB) and reported
`Unknown constant SDscan.Split.Line.proof`, as expected for the still-open
headline. Its three preceding completed-theorem axiom prints contained only
standard axioms (`raw/line/requested-axioms-final.log`). The temporary audit
file was removed; its failure was not hidden or replaced by an admitted theorem.

[observed] Final reachability data uses quoted 64-entry chunks. The full
affected proof graph rebuilt successfully in **495.9 s / 3.92 GB**
(`raw/line/proof-chunked-reach.log`). The same formerly heaviest standalone
module, `Prior/ReachChecks/G09.lean`, now measured **6.3 s / 3.49 GB**
(`raw/line/module-peaks/prior-reach-g09-chunked.log`). Among the individually
profiled modules in the final representation, `RootChecks/G07.lean` remains
largest at **5.01 GB**. The historical and failed-development peaks above
are retained rather than replaced by this smaller measurement.

[observed] The refreshed default build passed (3.3 s / 0.20 GB,
`raw/line/lake-build-final-2.log`). The refreshed requested axiom audit
reported the same missing headline constant (1.7 s / 3.03 GB,
`raw/line/requested-axioms-final-2.log`); all five completed theorem audits
in that file reported exactly `propext`, `Classical.choice`, `Quot.sound`.
The temporary failing audit module was removed.

## Exact unfinished obligation

[observed] No proof or refutation of the frozen `LineRow` was obtained.
The current sufficient missing premise, written in the `SDscan.Split.Line`
namespace, is:

```lean
∀ (run : SDscan.Split.Run 3) (trace : SourceTrace run),
  ∃ old : SShape.Run,
    old.a = run.a ∧ old.target = Baseline.scalar run ∧
      ReducedBaselineBridge run trace old
```

[observed] `proof_of_reduced_baseline_bridge` already converts that premise
into `LineRow`. `IndirectProvenance` is another sufficient interface. The
actual scalar-prefix mirror reaches the first native entry, and the actual
native block exit preserves bytes and canonical homes, but the proof does not
restore a live GP/private-word relation to a scalar prefix at its continuation.
Consequently it does not establish the protected indirect stores and shared-byte
indirect reads for all later source prefixes. The unbridged entries are exactly
1832, 3361 and 3669; their first exits are 1889, 3446, 3677 and 3719.

## Required handoff checks

[observed] Every command below used the memory guard. `lake` and `lean`
ran only in `validator-dscan/`. The final repository gate included all new
files through an isolated Git index and object directory under `/private/tmp`;
the real worktree index was not changed.

| Check | Result | Guard measurement / log |
|---|---|---|
| `lake build` | Pass | 3.3 s / 0.20 GB; `raw/line/lake-build-final-2.log` |
| `lake build SDscan.Split.Line.Proof` | Pass | 495.9 s / 3.92 GB; `raw/line/proof-chunked-reach.log` |
| `lake env lean -M 30000` with requested axiom print | **Fail: headline constant absent** | 1.7 s / 3.03 GB; `raw/line/requested-axioms-final-2.log` |
| `npm run check` | Pass: 22/22 caps tests; issues; 130 LLP docs / 8,302 refs; 0 errors / unchecked | 5.3 s / 0.06 GB; `raw/line/npm-final-2.log` |
| `git diff --check` | Pass | `raw/line/git-diff-check-final-2.log` |
| `git diff --cached --check` in isolated index | Pass, includes all new files | `raw/line/git-diff-cached-check-final-2.log` |

[observed] A final source audit found 294 Lean modules, no temporary probes
or failing audit source left behind, no added axiom or forbidden proof tactic,
and no import from another dscan row directory. Git status showed only the new
`validator-dscan/SDscan/Split/Line/` directory. The frozen hashes still were:

- `Rows.lean`: `8b6f6707c5cb7f0e61019862733197f966cb9407b51af099e8d28cc5f75dce9a`
- `Assembly.lean`: `8e37017311f88c980d4ed9233b118ad53a4b5cf92722331f3d99e7c3e37f9189`

[observed] No commit was made. The closed theorem requested by this lane is
not among the delivered declarations. The local scan and partial caller proofs
are reviewable through `Proof.lean`; the open sufficient premise is recorded
above rather than postulated.

[observed] The handoff repository gate passed again (4.3 s / 0.06 GB,
`raw/line/npm-handoff.log`) with the same 22/22 caps tests and zero LLP errors.

[observed] End checkpoint: **2026-10-31T07:41:07Z**, elapsed **6h 59m 45s** from the recorded start, at the fixed 07:41Z deadline.
The final guarded whitespace checks passed (`raw/line/whitespace-handoff.log`).
The requested `SDscan.Split.Line.proof` remains open; no kernel-checked
refutation was found. Remaining estimate: **6–12 additional lane-hours**
[inferred], with the bridge or a source-only pointer invariant still to prove.
