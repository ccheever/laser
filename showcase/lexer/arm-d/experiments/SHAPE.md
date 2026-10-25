# S4 shape checkpoint: program changes help; cheap layers still miss 3×

[inferred] **No tested shape with `combined` reaches 2–3× arm (b).** The
best composition is **4.375× / 4.348×**, or **6.673 / 6.612 ms**, in two
sessions. Register reuse remains the next layer under
[§11.8 decision 4](../../../../llp/0002.003-validated-native-backend.rfc.md#118-s4-the-route).
It is not sufficient by itself: the same shape with `postopt` is
**3.414× / 3.402×**, still above 3× and slower than arm (c).
These measurements do not establish an upper bound on further shape work.

[observed] Shape is a substantial constraint in the original program:
`all + base` takes **11.230 / 11.133 ms**, versus **32.364 / 32.114 ms**
for proved S3. `all + combined` has slightly lower medians than the frozen
shape's `postopt-s1` (**6.762 / 6.710 ms**), with overlapping ranges, without
reusable allocation or an S1 splice.
Inlining alone makes `base`/`combined` slower; simplifying before and after
inlining is necessary for the winning composition. Source: tables below.

## Boundary and construction

[observed] All candidates are separately constructed by
[ShapeRewrite.lean](ShapeRewrite.lean), checked by `Program.validate`, and
compiled by the existing `compiler.compile`, unchanged. No proof was attempted.
The frozen IR, `Validator.S3`, its axiom audit and the deployed image/words
are byte-identical to HEAD (26 files checked by content comparison).
The S3 frozen-program hash remains
`e571fb60f5c09c7fc292ba03197a2075456b7008b04d5a7cffbc46c0c0dbf824`.
Experimental images have no theorem or receipt and retain the existing
UNVERIFIED stderr label and full loaded-image/executable digests.

[observed] The shapes use existing scalar expressions, structured control,
loads/stores, calls and constant pools; no vector surface or compiler recipe
was added. Exported frames drive the same prototype passes rather than the
frozen frame offsets. The experimental harness allocates that exact frame
extent; the default arm (d) harness is untouched. Sources:
[shape.py](shape.py), `promote.py`, `image.py`, experimental `build.rs`.

| Shape | Construction | Hot locals: emit / ident / scan / root | Private bytes |
|---|---|---:|---:|
| frozen | S3 control | 40 / 68 / 455 / 375 | 25,904 |
| emit-flat | Four scalar stores and increment; range/overflow guards remain | 12 / 68 / 455 / 375 | 25,696 |
| ident-table | Cursor loop; 256-byte word table and 256-byte letter table; hyphen uses original `at` lookahead | 40 / 6 / 455 / 375 | 25,424 |
| inline | Frozen emit/ident/punct bodies cloned into scan/root; alpha-renamed locals and direct inout aliases; continuation-passing returns | 40 / 68 / 586 / 405 | 27,200 |
| scan-locals | Original 101-literal rule extended to root; copy substitution, pure predicate collapse and dead names | 40 / 68 / 88 / 80 | 20,608 |
| all | emit-flat + ident-table + scan-locals, then inlining, then scan-locals again | 12 / 6 / 93 / 80 | 19,936 |
| all-no-inline | Composition control omitting inlining; otherwise the same cleanup | 12 / 6 / 88 / 80 | 19,888 |

[observed] Copy substitution retains snapshot assignments until unused-name
removal, invalidates expressions when their dependencies change, resets at
calls and starts loops with an empty environment. Pure predicates admit no
loads or calls. Their conditional guards/facts become path implications;
this avoids executing empty branch trees while retaining their obligations.
The compiler's nonsharing allocation format and 17 preferred registers remain.

## Two sessions, same controls

[observed] **Unofficial Studio B**, shared Apple M5 Ultra, macOS Arm64.
Only the 310 dev files, 32 committed goldens and accepted concatenation were
used; sealed benchmark held-out inputs were not opened. All 24 timed images
passed dev/golden span equality **before** timing. The goldens also passed
the common projection's expected-output comparison (arm b/c by equality with
those images). Sources: `raw/shape-verify-*.log`, `shape-verify-equal.json`.

[observed] Each session uses unchanged `bench/run.mjs`: nine rotating rounds,
50 timed samples/process, five warmups, calibrated batch 1, explicit
`--unofficial`. Session 2 reverses the binary list before rotation. Each cell
is the median of nine process medians, with their min–max; each ratio divides
by that session's arm (b) median. **432/432 rows** have 1,451,061 consumed bytes,
259,741 tokens and zero refusals. Input SHA-256:
`eb0a89da0b4ae5c1847d8e9d2260e8cacfdbb8f00dab2a3fd031b54e087d470b`.
Rust 1.99.1, clang 21.0.0, Lean 4.34.1, Node 26.11.1;
Rust release uses `-C target-cpu=native`, arm (c) its ordinary `-O3`.
Load/uptime and image audits are retained in every JSONL row.

[observed] Static words count executable core instructions, including cold
functions and ingress, excluding pools, harness and probes. `postopt-s1`
includes its bridge and all 84 primitive words. `base` means unchanged
proved compiler applied to **unproved changed IR**, not a proved candidate.
Sources: `raw/shape-timing-{1,2}.jsonl`, `shape-results.json`, per-image
`*-dynamic.json` and `bc-static.json`; generated by
[shape_summary.py](shape_summary.py).

| Row | Session 1 ms [min–max] | /b | Session 2 ms [min–max] | /b | Code words | Dev/goldens |
|---|---:|---:|---:|---:|---:|---:|
| arm-b | 1.525 [1.479–2.023] | 1.000× | 1.521 [1.505–1.545] | 1.000× | 1738 | 310/32 ✓ |
| arm-c | 2.936 [2.891–3.724] | 1.925× | 2.932 [2.880–2.996] | 1.928× | 3474 | 310/32 ✓ |
| arm-d-proved | 32.364 [32.120–34.255] | 21.218× | 32.114 [32.043–32.567] | 21.116× | 17707 | 310/32 ✓ |
| combined | 17.027 [16.935–17.367] | 11.163× | 16.969 [16.940–17.296] | 11.158× | 8266 | 310/32 ✓ |
| postopt | 8.011 [7.958–8.241] | 5.252× | 8.023 [7.949–8.128] | 5.275× | 6013 | 310/32 ✓ |
| postopt-s1 | 6.762 [6.694–7.393] | 4.433× | 6.710 [6.658–6.802] | 4.412× | 6141 | 310/32 ✓ |
| emit-flat-base | 30.621 [30.458–32.201] | 20.075× | 30.497 [30.266–31.072] | 20.053× | 17562 | 310/32 ✓ |
| emit-flat-combined | 15.836 [15.672–16.642] | 10.382× | 15.691 [15.653–15.966] | 10.318× | 8001 | 310/32 ✓ |
| emit-flat-postopt | 7.619 [7.583–7.900] | 4.995× | 7.645 [7.529–7.886] | 5.027× | 5935 | 310/32 ✓ |
| ident-table-base | 26.774 [26.596–27.635] | 17.553× | 26.684 [26.443–27.625] | 17.546× | 17171 | 310/32 ✓ |
| ident-table-combined | 14.873 [14.724–15.774] | 9.750× | 14.760 [14.718–15.230] | 9.705× | 8037 | 310/32 ✓ |
| ident-table-postopt | 7.088 [6.986–8.507] | 4.647× | 7.032 [6.976–7.310] | 4.624× | 5895 | 310/32 ✓ |
| inline-base | 32.686 [32.359–35.039] | 21.429× | 32.456 [32.317–33.063] | 21.341× | 27276 | 310/32 ✓ |
| inline-combined | 19.459 [19.244–19.956] | 12.757× | 19.285 [19.262–19.581] | 12.680× | 13585 | 310/32 ✓ |
| inline-postopt | 6.717 [6.635–7.112] | 4.404× | 6.722 [6.613–6.822] | 4.420× | 8909 | 310/32 ✓ |
| scan-locals-base | 20.272 [20.025–21.542] | 13.290× | 20.055 [19.975–20.329] | 13.187× | 14372 | 310/32 ✓ |
| scan-locals-combined | 10.720 [10.676–11.690] | 7.028× | 10.754 [10.673–11.009] | 7.071× | 7203 | 310/32 ✓ |
| scan-locals-postopt | 7.676 [7.597–9.572] | 5.032× | 7.665 [7.593–7.764] | 5.040× | 5948 | 310/32 ✓ |
| all-base | 11.230 [11.133–12.066] | 7.362× | 11.133 [11.109–11.324] | 7.320× | 14665 | 310/32 ✓ |
| all-combined | 6.673 [6.597–6.832] | 4.375× | 6.612 [6.566–6.742] | 4.348× | 7313 | 310/32 ✓ |
| all-postopt | 5.208 [5.138–5.415] | 3.414× | 5.174 [5.133–5.444] | 3.402× | 6093 | 310/32 ✓ |
| all-no-inline-base | 13.641 [13.518–14.122] | 8.943× | 13.591 [13.489–13.747] | 8.937× | 13691 | 310/32 ✓ |
| all-no-inline-combined | 7.556 [7.487–7.915] | 4.953× | 7.551 [7.511–7.647] | 4.965× | 6719 | 310/32 ✓ |
| all-no-inline-postopt | 6.383 [6.297–6.970] | 4.185× | 6.313 [6.276–6.517] | 4.151× | 5752 | 310/32 ✓ |

## Dynamic instructions, separately counted

[observed] Millions of executed original instructions per accepted
concatenation, attributed to compiled function intervals. Counts exclude
probes and were never timed. Every one of the **22 counter images** separately
passed 310 dev files, the concatenation and 32 goldens. The baseline reproduces
SEARCH.md's exact **650,328,387** instructions; `combined` and `postopt` also
reproduce its **327,755,776 / 238,535,255** exactly. Sources:
[instrument.py](instrument.py), `raw/*-blocks.json`, `*-counts.txt`,
`*-dynamic.json`, `shape-counters-*.log`.

[observed] Inlined work is charged to scan/root. Emit and punct have zero
standalone calls in both inline compositions; ident_end still has **83**
standalone calls from vendor_end, versus **94,629** in the frozen shape.
Raw per-function JSON records calls, static words and instructions/call.
Cold helpers account for the difference between the five columns and total.
`postopt-s1` additionally executes **8.192 M** instructions in `ident_step`,
while its ident_end column includes the adapter and scalar fallback.

| Row | Total M | emit M | ident_end M | punct M | scan_line M | lex_spans M |
|---|---:|---:|---:|---:|---:|---:|
| arm-b | unavailable | — | — | — | — | — |
| arm-c | unavailable | — | — | — | — | — |
| arm-d-proved | 650.328 | 59.481 | 147.756 | 20.331 | 225.819 | 175.207 |
| combined | 327.756 | 42.857 | 68.374 | 10.102 | 106.322 | 89.173 |
| postopt | 238.535 | 37.143 | 52.084 | 7.590 | 71.141 | 63.235 |
| postopt-s1 | 198.607 | 37.143 | 4.164 | 7.590 | 71.141 | 63.235 |
| emit-flat-base | 614.224 | 23.377 | 147.756 | 20.331 | 225.819 | 175.207 |
| emit-flat-combined | 296.088 | 18.701 | 68.374 | 10.102 | 99.946 | 88.038 |
| emit-flat-postopt | 219.574 | 18.182 | 52.084 | 7.590 | 71.141 | 63.235 |
| ident-table-base | 528.849 | 59.481 | 26.276 | 20.331 | 225.819 | 175.207 |
| ident-table-combined | 275.474 | 42.857 | 17.986 | 10.102 | 104.432 | 89.173 |
| ident-table-postopt | 204.455 | 37.143 | 18.003 | 7.590 | 71.141 | 63.235 |
| inline-base | 666.137 | 0.000 | 0.243 | 0.000 | 461.270 | 182.890 |
| inline-combined | 301.085 | 0.000 | 0.113 | 0.000 | 196.993 | 93.051 |
| inline-postopt | 191.991 | 0.000 | 0.086 | 0.000 | 119.436 | 65.127 |
| scan-locals-base | 468.693 | 59.481 | 147.756 | 20.331 | 100.377 | 119.015 |
| scan-locals-combined | 261.035 | 42.857 | 68.374 | 10.102 | 66.180 | 62.594 |
| scan-locals-postopt | 229.947 | 37.143 | 52.084 | 7.590 | 66.701 | 59.086 |
| all-base | 277.291 | 0.000 | 0.043 | 0.000 | 136.335 | 119.178 |
| all-combined | 157.079 | 0.000 | 0.030 | 0.000 | 84.144 | 61.981 |
| all-postopt | 145.935 | 0.000 | 0.030 | 0.000 | 80.221 | 58.342 |
| all-no-inline-base | 311.109 | 23.377 | 26.276 | 20.331 | 100.377 | 119.015 |
| all-no-inline-combined | 178.031 | 18.701 | 17.986 | 10.102 | 58.858 | 61.459 |
| all-no-inline-postopt | 176.905 | 18.182 | 18.003 | 7.590 | 66.701 | 59.086 |

[observed] Per-call examples: frozen `emit` **229**, `ident_end` **1,561.4**;
`postopt` **143 / 550.4**; emit-flat + combined emit **72.0**;
ident-table + combined ident **190.1**. In `all`, comparing only
standalone leaf averages would omit almost all the corresponding work.

[observed] Arm (b)/(c) dynamic counts are **unavailable**, not inferred from
static code. A fresh read-only kperf probe reports `kpc_get_counting=0` and
`kpc_get_thread_counters=-1`; no machine setting was changed. Their optimized
functions also merge/integrate the IR leaves. Source:
`raw/shape-hardware-counters.json`. This is the requested metric left open.

## Exact prospective refinement obligations and price

[inferred] The following are obligations, **not proofs**. Let F be frozen
`lexerS3`; V be the exported candidate program; and `P_f` be the exact frozen
entry predicate in `LexerLeaf/Contracts.lean` or `LexerCore/Contracts.lean`,
not merely the summary's postcondition. Relate inputs by equal formal values,
inout alias graph, caller-owned cells, public memory and initialized public
bytes, modulo fresh private-cell renaming. V's added tables must have exactly
the pinned bytes in disjoint immutable constant regions. Frames may differ.

[inferred] For every such pair of entries satisfying `P_f`, require finite,
non-failing executions of F.f and V.f with **identical returned values,
formal inout values, caller-owned cells, public memory and public initialization**
on exit; V must establish AccessSafe, ImmutablePreserved and the same writable
footprint. Private locals and execution fuel may differ. For root, include
actual return, `(ntok,nref,consumed)` and `observeChecked` equality. This is
stronger than dev equality and stronger than re-establishing loose bounds.
Transport unchanged callees' summaries and compose at every changed call site;
then obtain words from S3's existing lowering theorem for V. The frozen
function references below identify the exact right-hand sides.

| Variant | Exact additional function-local obligation | Estimated local proof lane-hours |
|---|---|---:|
| emit-flat | Versus `F0006.lean` / `LaserFragment.fn_933`: under frozen emit entry, refusal writes nothing; otherwise initialize the identical 16 token bytes at old ntok, pack `(col<<8) OR kind`, increment only ntok, preserve all other cells/prefixes. Derive conversion and shift guards from the existing bounds. | 1–3 |
| ident-table | Versus `F0008.lean` / `LaserFragment.fn_945`: return the identical first cursor j where `j=limit` or `wordByte(b[j]) OR (b[j]=45 AND letterByte(at(j+1)))` fails; accept every preceding cursor. Prove all 256 entries/table, byte indexing, exact lookahead, break/limit behavior and no writes. Bounds/progress alone do not establish this equality. | 2–6 |
| inline | Versus `F0016Z.lean` / `LaserFragment.fn_934` and `F0017Z.lean` / `LaserFragment.fn_935`, using unchanged fn_933/fn_945/`F0015.lean` / `LaserFragment.fn_951`: each substituted call preserves argument snapshots, result assignment, inout aliases and caller continuation. Punct's early returns exit only its cloned body; ident's loop breaks remain local. Shared cloned locals require assignment-before-read and nonescape at every site. | 4–10 |
| scan-locals | Versus fn_934/fn_935: literal/copy substitution and predicate folding preserve exact branches, loop cursor/rank behavior, returned error codes, bad_col, tokens/refusals and scratch writes. Prove environment validity at joins/backedges/calls and path-guard equivalence. Do not replace exact output equality with ScanReturned's bounds. | 5–12 |
| all | Simultaneously substitute emit/ident, refine the two callers, then discharge the same cleanup obligations on the inlined bodies. Preserve original pool/other helpers and derive the frozen root observation by composition. | 11–26 |
| all-no-inline | Same substitutions/caller cleanup, retaining ordinary function calls; omits the cloning/continuation obligation. | 7–17 |

[inferred] Each row additionally needs approximately **0.25–1 lane-hour** for
its ProgramContract/frame/pool transport, compiler/certificate instantiation,
regenerated literal and exact deployment checks. Overlapping row estimates
must not be added. They exclude proving `combined` (**10–20 h**, SEARCH.md)
or the reusable-allocation stack (**22–42 h** scalar total there). No new
instruction encoding lemma is anticipated; all used forms already compile.

[observed] Calibration: [SEARCH.md's proof table](../../../SEARCH.md#price-the-proof-not-just-the-speed)
prices the original literal substitution at **0.75–2 h local + 0.25–0.75 h
instantiation**. [§11.7](../../../../llp/0002.003-validated-native-backend.rfc.md#117-s3-the-generic-verified-lowering-proved)
records **6 h / 16 helper summaries**, **18.5 h** core IR composition,
**23 h** generic simulation, **56 h** total, and split proof rows of
**13–125 minutes**. The generic work took roughly four times its revised
estimate. These are measured historical costs, not new S4 proof timings.

[inferred] The small emit estimate allows several helper-summary units;
ident allows a loop plus two finite tables; caller rewrites allow several
hard split rows and about one-quarter to two-thirds of S3's 18.5 h core
composition cost. All overlaps these, rather than charging each rewrite
again. Uncertainty is at least a factor of two; difficult generic automation
may repeat S3's 4× miss. Apply the §11.5 one-hour reassessment/two-hour stop
to any actual attempt. No ratification or proof acceptance is claimed here.

## Checkpoint and reproducibility

[inferred] Choices within the brief: two byte tables instead of a bit-packed
class table; shared renamed callee locals per caller instead of one set per
call site; continuation-passing return elimination; direct buffer/inout aliases;
no cold-function deletion. Copy expansion is capped at 40 expression nodes,
unused-name pruning at eight passes, and the composition cleans up on both
sides of inlining. An extra no-inline composition tests that choice. Variant
frames retain 16 unused tail bytes from the initial counter layout; the final
probes use a stack cell so x6 may be used by S1. The shared prototype passes
receive exported frame metadata and support byte-aligned pools. None of these
choices changes the frozen program or the compiler's allocation predicate.

[observed] On the winning shape, `postopt` reduces `combined`'s **157.079 M**
instructions to **145.935 M** (7.1%), but reduces time about **22%**. Shape plus
cheap cleanup already removes **75.8%** of S3's original dynamic instructions.
The remaining allocated result is about **1.77× arm (c)** in both sessions.

[inferred] Follow decision 4's **register-reuse branch**, retaining the shape
candidate for later local proof. The data supports neither skipping reuse
at the 2–3× checkpoint nor claiming reuse alone will reach parity with (c).
Program shape explains a large part of the initial gap; memory placement
still buys meaningful time after it. Further shape/lowering work remains
needed beyond this measured combination.

[observed] Reproduce with the baseline arm builds/copies in
[README.md](README.md), then `python3 .../shape.py export`, `build`, `controls`,
`verify`, `bench --session 1`, `bench --session 2`, `counts`, and
`python3 .../shape_summary.py`. All commands run from the repo root; the
exporter alone runs one `lake env lean --run` in validator. Generated IR
representations, assembly, frame metadata, executables, digests, tables,
counter traces, timings and logs stay under ignored `raw/`.

[observed] Chosen measured image digests: all + combined
`7e8d76a229a786ac6dedf4f100a17f93acb2c7e11bef513154218a45d6f61d64`;
all + postopt
`30c5b976df262322c117ab12c93a41b7e8c2db5db24c0c7161bea6251a25e2b4`.
Full executable bindings and all other digests are in `raw/shape-results.json`.

[observed] Verification: release builds of arms b/c/d passed; d ran its
unchanged literal receipt hook. `shape.py export/build/controls/verify/counts`
passed; two timing sessions passed **216/216** each. Independent
`analysis.py --static` gives b **1,738**, c **3,474** core words. Default
`LEAN_NUM_THREADS=1 lake build` passed **4,394 jobs**, exact S3 audit **zero
admissions**, only the standard three headline axioms; sampled peak process
RSS in that warm build **91,848,704 bytes**. The 26 frozen/S3/image files
compare equal to HEAD. Final-source re-export reproduced all 18 IR/assembly/
frame artifacts byte-for-byte; `check_splice.py` passed all 84 S1 words.
`shape_summary.py` verified all 432 rows and their available image/executable
bindings. `git diff --check` passed.

[observed] Repository gate: `npm run check` passed: 22/22 cap regressions, issue format,
127 LLP documents / 2,126 refs, zero errors, 4.79 s. New files remain untracked as
requested; the gate only sees tracked files, so the orchestrator must rerun
it after adding them. No commits, staging, subprocess agents, remote work,
proofs, new crates, frozen-file edits or held-out execution occurred.

[observed] UTC milestones (`date -u`), source `raw/shape-milestones.txt`:
start **2026-10-25T21:30:21Z**; initial five shapes span-equal
**21:40:49Z**; final six compositions × three pipelines span-equal
**21:46:18Z**; first timing **21:46:18–21:49:08Z**;
second interleaved timing **21:49:30–21:52:18Z**;
SHAPE.md written **2026-10-25T22:03:32Z**; session end **2026-10-25T22:03:32Z**.
All finished within the three-hour deadline (**2026-10-26T00:30:21Z**).
