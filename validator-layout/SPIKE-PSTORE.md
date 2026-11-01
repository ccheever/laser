# P-store measurement spike

[observed] Note added by the orchestrating agent when landing: the spike's
`Layout/Dscan/Spike/` files now live in `Layout/Dscan/PStore/`, with
`PStore.lean` renamed to `Proof.lean` and namespace `Layout.Dscan.PStore`.
The proof builds unchanged against the review-round-1 statements. Paths
and names below are the spike's originals.

[observed] Lane `sc-layout-spike`, Studio B, 2026-11-01. Start:
**15:58:47 UTC** (`date -u`). Stop by **16:58:47 UTC**, the earlier of the
60-minute cap and the supplied 17:05Z deadline. No commits, agents, network,
remote commands, proved-package edits, or repository gate are authorized here.

## Timestamped progress

- **15:58:47Z** [observed] Clean worktree. Read repository rules, scope fence,
  root LLP and foundation/current links using `llp-orient` (read-only).
  Governing boundary: LLP 0002.003 §3.1/§3.3 and LLP 0002.003.001 §7.14;
  exact task is frozen `IndirectSlice true` in `Layout/Dscan/Slices.lean`.
- **15:59:57Z** [observed] Read `Slices`, `Relation.AccessAt`, SPLIT's policy and
  P-store/P-read rows, `FrameScope`, `SliceP.Scope/Shape`, Line baseline
  domain/store traversals, and Quote/Line native store paths. `FrameScope`
  retains classification; P's public-read projection includes saved links.
  `StoreOutside` reverses the direction of the byte-window exclusion and
  additionally protects both old/new pools. Initial inspection confused the
  scalar cursor's x6 store with the native gap; corrected below. No theorem
  proved yet.

- **16:01Z** [observed] Evaluation census: 632 scalar memory stores in the
  4,423-word prefix; 65 are non-direct. All four changed ranges contain zero
  non-direct stores. Chose Line (76 and 4360–4375), plus inherited stores
  58 (64-bit immediate) and 2622 (32-bit indexed) as concrete word pins.
- **16:06:21Z** [observed] First full-array `decide +kernel` census failed
  with kernel memory exhaustion after 134.1 s, 31.48 GB peak. It proves
  nothing. Replaced full-array reduction with small chunk-getter checks;
  the complete census remains evaluation evidence in `raw/pstore/census-v3.log`.
- **16:08:29Z** [observed] `LineStores.lean` elaborated the strengthened
  native `entry_execution`, `pair_at_line`, and `boundary_line`: all emitted
  instructions are non-storing. First output write failed because the new
  `.lake` subdirectory did not exist; rerun passed in 2.4 s, 3.24 GB.
- **16:10:07Z** [observed] `PStore.lean` local bridges pass (5.1 s, 4.22 GB):
  changed native ranges contain no indirect stores; dscan's slot exclusion
  reverses into layout byte windows; both canonical pool regions are
  excluded using shared fixed regions and both input contracts.
- **16:11Z** [observed] `ReplayStores.lean` passes with the instrumented
  ordinary/macro/terminal traversal and a complete image-4 returning path
  carrying link-store scope (2.0 s, 3.24 GB). Stages 1–3 reuse the existing
  closed `stage_bridge` with Line's protected slots, then weaken to links.
  Only the final Line traversal needed new policy instrumentation.
- **16:12:41Z** [observed] `AccessAt` conversion passes for arbitrary
  environments: store safety supplies fixed-region bytes; the retained
  store scope supplies links; paired contracts supply both pools.
- **16:13:30Z** [observed] The **entire frozen `IndirectSlice true`** passes,
  not merely one store or region. `PStore.proof` has no extra premises.
  `raw/pstore/proof-v8.log`: 6.3 s, 4.31 GB peak; axiom report is exactly
  `propext`, `Classical.choice`, `Quot.sound`. No `sorry`, admitted goal,
  `native_decide`, unsafe tactic, custom axiom, or universal policy premise.
- **16:15:18Z** [observed] Fresh importing audit checks the exact public
  type and prints its proof/axioms, then enumerates every non-direct memory
  instruction (`raw/pstore/audit.log`, 4.7 s, 3.29 GB). Scope inspection:
  only three new Spike files and this report; no tracked file edits.
- **16:16:37Z** [observed] Clock check and price arithmetic. Correction:
  scalar word **74** is the direct cursor store; native **4360–4375 has no
  stores at all**, as retained in `LinePolicy.gap_nonstoring` and the
  strengthened native execution theorem. The initial region description
  was an inspection error, not a proof result.
- **16:18:40Z** [observed] Final audit passes: exact frozen type, allowed
  axioms, no source admissions, whitespace and scope. Proof work stopped;
  total spike including report/audit is **1,193 seconds = 0.3314 lane-hours**,
  comfortably inside the cap. No Lean process remains running.

## What is actually proved

[observed] `Layout/Dscan/Spike/PStore.lean` exports:

```lean
theorem Layout.Dscan.Spike.PStore.proof : Layout.Dscan.IndirectSlice true
```

[observed] This is the statement at frozen HEAD
`cff5e0f6d7e54fef1acdf99b80b26f0c9e5d6d0f`. It quantifies every checked
candidate, paired entry, supplied completed old execution, typing, and
non-direct store prefix. Both immediate and indexed stores receive the exact
`AccessAt`, including **every byte** of all saved links and both pools.
Words 58 and 2622 have concrete kernel decode pins. The proof covers every
other store too; it does not assume the desired policy on that prefix.

[observed] The construction is:

1. Reuse the closed stage-3 footprint on the actual predecessor trace.
   Its store field already excludes Line's protected slots, which include
   all saved links. Weaken that field to links.
2. Instrument the existing final Line replay. Unchanged instructions retain
   actual addresses under `Boundary`; the native list has no stores at
   any interior, including repeated loop visits. All cases join one returning
   image-4 execution with a store monitor.
3. Apply dscan's deterministic `prefix_policy` to the **supplied** old-run
   prefix. No equal-fuel or same-source-witness assumption is introduced.
4. Reverse the link byte-window exclusion. Old `DataSafe` places each store
   byte in a writable fixed region. `Pairing.fixed` and the two contracts
   exclude both constant-pool regions from that same fixed region.

[observed] **No dependency on `Layout.Dscan.Related.pc`.** The proof never
constructs or consumes layout's `Related`. It uses dscan's existing
`Line.Boundary.pc` inside the independent old-image replay. The frozen
`Slices.lean` and `Relation.lean` are unchanged. `Typing.step` is unnecessary
for stores: the address obligation is proved for every environment.

## Reuse that fit, and adaptations that were necessary

| Material | Result [observed] |
|---|---|
| `Bridge.stage_bridge`, `line_source_footprint`, `Footprint.stores` | Fit directly. Earlier Helper/Inline/Quote substitutions, including Quote recovery, already retain store scope. No new stage-1–3 traversal was needed. |
| `SliceP.classified_scope` / `FrameScope` | Used transitively through the existing footprint producer. The stronger classification need not be separately threaded again for stores. |
| `Line.memory_addresses`, `demand_inputs`, `Boundary` | Fit directly for ordinary instructions; the equality is an actual byte address, not just equal scalar tags. |
| `loop_member`, `nonStoring_stores` | Fit directly for every native Line instruction and repeated loop. |
| `Line.entry_execution`, `pair_at_line`, `boundary_line` | Needed stronger conclusions retaining `code.all nonStoring = true`. Their existential interfaces discard this fact. Spike copies their proof bodies in `LineStores.lean` (284 lines). |
| `Line.replay_bounded` | Needed an extra `PolicyPath StoreGuard` field in its returned path and append/ordinary/native/terminal cases. `ReplayStores.lean` is 172 lines. |
| `Bridge.prefix_policy`, `SourceExecution.path`, `ExecutablePath.in_code` | Fit directly to transfer the new monitor to the arbitrary frozen old-run prefix. |
| `Baseline.shaped_domain` and public-read projection | Not needed for this store proof. Public-read membership cannot replace read-byte link exclusion. |
| Pool protection | New adapter uses canonical pool-region membership, both contracts, and shared fixed regions. Old safety alone would not exclude the newly placed pool. |

## Word census

[observed] Enumerated the frozen Lean words with `Arm64.decode` across all
**4,423 prefix words**, including holes. This is a static-site count, not a
dynamic execution count. The non-code suffix is excluded. Evaluation reports
**632 stores: 567 direct x6 stores and 65 non-direct stores**. No pair stores
were found. The full count is evaluation evidence, not a claimed kernel
count theorem; the first attempted full-array kernel count failed as logged.

| Non-direct store form | Sites |
|---|---:|
| 8-bit immediate offset | 7 |
| 32-bit immediate offset | 42 |
| 64-bit immediate offset | 13 |
| 32-bit register indexed (`uxtx`, shift 0) | 3 |
| **Total** | **65** |

[observed] Sixty immediate stores have offset zero; words 2627 and 2632 have
offsets 4 and 8. Indexed stores are **2622, 2845, 2867**, each `[x1+x0]`.
There are no non-direct 16-bit, Q, pair, pre-index, or post-index stores.

[observed] Immediate-store indices (62):

```text
58 66 314 322 330 350 370 379 388 402 424 438 463 471
489 498 507 521 578 586 610 619 628 642 662 773 787 805
815 825 853 878 887 896 910 944 953 962 976 999 1008 1017
1031 1731 1739 1748 1762 1767 2627 2632 2642 3294 4260
4279 4286 4293 4298 4316 4324 4333 4347 4351
```

[observed] None of the 65 sites belongs to a changed native region.
`changed_native_has_no_indirect_stores` kernel-checks an overapproximation
of their union using dscan's chunk getter (the inline range also checks
unchanged word 3362). The selected Line native region has no stores at all.
The store work is preservation of inherited sites across native substitutions.

[observed] For the P-read analogy, the same audit finds **136 non-direct
loads**: 89 indexed bytes, 31 immediate 64-bit loads, 6 immediate Q loads,
5 immediate 32-bit loads, and 5 immediate byte loads. It finds no literals.

## Blocker and verification

[observed] **No remaining blocker to the frozen P-store proposition.** The
initial kernel census memory failure was avoided using chunk getters and an
evaluation census. This spike does not assemble any other layout slice or
prove the laid-out image's headline. It adds no export to the frozen bundle.

[observed] Successful guarded commands, all from `validator-layout/`, with
`LAKE_JOBS=1 LEAN_NUM_THREADS=1`, one Lean process at a time:

```sh
python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/pstore/line-stores-v2.log lake --offline env lean -M 30000 -j 1 -o .lake/build/lib/lean/Layout/Dscan/Spike/LineStores.olean Layout/Dscan/Spike/LineStores.lean
python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/pstore/replay-stores-v3.log lake --offline env lean -M 30000 -j 1 -o .lake/build/lib/lean/Layout/Dscan/Spike/ReplayStores.olean Layout/Dscan/Spike/ReplayStores.lean
python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/pstore/proof-v8.log lake --offline env lean -M 30000 -j 1 -o .lake/build/lib/lean/Layout/Dscan/Spike/PStore.olean Layout/Dscan/Spike/PStore.lean
python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/pstore/audit.log lake --offline env lean -M 30000 -j 1 raw/pstore/Audit.lean
```

[observed] Fresh importing audit accepts the exact frozen type and reports
only the three standard axioms. No tracked files changed. No commits,
staging, stash, agents, network, remote commands, dependency rebuilds, or
`npm run check` were performed. Ignored raw files retain successful and
failed logs, census code/output, the compact JSON census, and audit source.

## Price

[observed] Start → accepted complete P-store: **15:58:47–16:13:30Z =
883 seconds = 0.2453 lane-hours**, including orientation, census and the
failed 134-second kernel census. All 65 static store sites are covered by
one shared proof, so a per-site linear completion rate would be misleading.
There are four main adapter layers: native-interface retention, final replay
monitor, full-byte/pool conversion, and arbitrary-prefix/slice closure.
The inclusive measured rate is **0.2453 / 4 = 0.0613 h per layer**.

[inferred] **Price all of P-store at 0.5–1 lane-hour total**, including this
spike and allowance to review/trim the copied adapters and integrate the
export: **0.2453 × 2–4 = 0.49–0.98 h**, rounded. This is an integration
allowance, not another unproved policy obligation. The frozen universal
statement already passes. This measurement does **not** support 4–10 h for
P-store; SPLIT's 1–2 h is conservative on this image with this reuse route.

[inferred] **Price P-read at 2–4 lane-hours**, with much lower confidence.
Arithmetic anchor: **0.2453 × (136 / 65) × 4 = 2.05 h**; allow up to roughly
twice that for the unmeasured typing/pool-bound work. The site ratio is a
rough complexity multiplier, not a demonstrated linear proof rate; four is
the number of transformation stages where the stronger read domain may
need retention, whereas stores reused the already exported stage-3 scope.
Reads must retain fixed/pool membership **and** link exclusion, account for
the six native Q loads, and connect the supplied typing's pool tags with the
bounded pool address. The existing public-read projection is insufficient.
No P-read proof or completion-rate measurement was attempted. A read adapter
that cannot retain these objects cheaply would invalidate this forecast.

