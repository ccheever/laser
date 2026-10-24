# S0 lexer profile: accepted dev input

[inferred] The orchestrator's corrected S0 lane brief, 2026-10-24, requires
`bench/raw/dev-accepted.cat` for tuning/profile work. [observed] Earlier
`dev.cat` measurements timed token suppression after a refusal for much of
the input; they are excluded. This report measures only lex calls, using the
shared span/refusal ABI and `lexer_common::harness_main`. Projection, file
I/O, padding, allocation, warmup, and JSON are outside timing.

[observed] The final profile uses the accepted 309-file concatenation:
1,451,061 bytes, 259,741 tokens, zero refusals, complete consumption in every
full run. It has 27,914 LF bytes: **51.98 bytes per LF**, about 52,
not the ladder input's 330,800 / 24,400 = **13.56 bytes per LF**.
The identifier spans average 553,544 / 94,629 = **5.85 bytes** (about 5.9);
ordinary identifiers alone average 552,041 / 94,546 = 5.84 bytes.
Sources: input byte/LF counts and ordinary `--spans` records, rechecked
2026-10-24 in round 3. Input SHA-256:
`eb0a89da0b4ae5c1847d8e9d2260e8cacfdbb8f00dab2a3fd031b54e087d470b`.
There was no benchmark held-out access. Separate per-file runs process all
310 dev files, with exactly one refused file, without allowing its refusal
to suppress output from other files. Sources: `bench/README.md`,
`arm-b/raw/accepted-profile-final.jsonl`, `arm-b/raw/accepted-per-file-final.jsonl`.

## Method and the meaning of the three shares

[observed] Arm (b) has Cargo features `no-output`, `no-state`, and
`classify-only`. Arm (a) is instrumented in temporary copies by
`arm-b/measure.py`; the source in `arm-a/` is unchanged. Each replacement
asserts its expected source occurrence count, so source drift cannot silently
turn an ablation into a no-op. The temporary builds preserve arm (a)'s
ordinary release settings. Both arms use `RUSTFLAGS='-C target-cpu=native'`.
This historical profile measured `prefix-1,paired-lines`, with ThinLTO
and one codegen unit; round 3's selection and three-input tuning results
are in [arm (b)'s notes](arm-b/NOTES.md#round-3-review-fixes-and-tuning). Source and binary hashes are in the local profile logs.

[observed] The output ablation removes observable token-buffer stores,
retaining counts, token boundaries, last-token bookkeeping, and refusals.
Arm (a)'s template-frame scratch stores remain, because scanning requires
them. The state ablation removes indentation stack changes, saved-stack
copies, attribute marking, bracket depth updates, and declaration-triggered
depth reset; depth stays zero. It preserves physical-line traversal, trim and scanning, but depth zero
causes a newline on every content line, including lines that originally lay
inside brackets. Structural token counts consequently change: full/no-output report 259,741; no-state/neither report 243,230.
These builds are profiling instruments, not conforming alternative lexers.

[inferred] State and output interact, so a single subtraction depends on
which is removed first. Use both removal orders symmetrically. With median
times `F` (full), `NO` (no output), `NS` (no state), `N` (neither):

```text
token output = ((F - NO) + (NS - N)) / 2
serial state = ((F - NS) + (NO - N)) / 2
byte classification/scanning residual = N
```

[inferred] These three estimates sum to `F`; they are **not sampled hardware
instruction shares**. In particular, the classification bucket includes
boundary scans, punctuation dispatch, string/template work, physical-line
traversal/trim, residual control flow, counts, and scratch setup. Removing stores also lets the optimizer remove record construction and
bookkeeping dependencies; the difference cannot isolate physical store cost.
The zero-depth state stub changes structural output and branch layout.
Epoch bumps and attribute-kind tests survive in the residual, so it includes
some real serial state. No
ablation can remove a dependency without changing the optimized program.

## Historical split estimates and raw ablation times

[observed] Nine alternating-order rounds, 301 timed iterations and 30 warmups
per variant; values below are medians of per-round medians. Measurement
window: 2026-10-24 18:38:20–18:39:24 UTC; one-minute load 2.62–7.28. This is
the development machine, not an official quiet-machine benchmark.
Source: `arm-b/raw/accepted-profile-final.jsonl`.

| Estimated share of full lex time | Arm (a) | Arm (b) |
|---|---:|---:|
| Byte classification / scanning residual | 83.3% (2,220.0 µs) | 82.0% (1,173.7 µs) |
| Serial indentation / bracket state | 14.1% (375.8 µs) | 14.6% (209.1 µs) |
| Token output stores | 2.5% (67.8 µs) | 3.3% (47.8 µs) |

| Ablation | Arm (a), µs | Arm (b), µs |
|---|---:|---:|
| Full | 2,663.625 | 1,430.541 |
| No token stores | 2,515.875 | 1,366.959 |
| No serial state | 2,207.833 | 1,205.709 |
| Neither | 2,220.000 | 1,173.667 |
| Independent classifier-only pass | 5,654.083 | 369.167 |

[observed] Full throughput is 544.8 MB/s for arm (a), 1,014.3 MB/s for arm
(b), about 1.86× on this dev run. Each consumes the entire input. Repeating
the attribution per individual round gives broad ranges: arm (a) scanning
78.3–89.1%, state 9.0–16.4%, output 1.6–5.3%; arm (b) scanning 73.2–87.4%,
state 9.8–22.1%, output −0.7–10.3%. The negative marginal estimate in one
round is measurement/code-layout noise, not a physical negative cost.
[inferred] The supported conclusion is **scan ≫ state ≫ output**.
The printed shares are layout-dependent attribution estimates with the
per-round ranges above. Output crosses zero; 3.3% is not an identified
physical store fraction. These estimates establish neither an optimization
ceiling nor a verification budget.

[observed] Classifier-only passes compute the same six-class per-byte
checksum: identifier bytes, digits, spaces/tabs, quotes/backticks, LF, and
punctuation. Arm (a) uses scalar Rust conditions; arm (b) uses 16-byte NEON
classification and a widening sum, plus an exact scalar tail. A checksum
test covers all byte values and 1,025 input lengths. [inferred] This is an
independent synthetic cross-check, not the residual's numerator: it tests
all six classes at every byte, while the real lexer selects relevant scans,
skips comment content, handles hyphen lookahead, and scans lines separately.
Its being slower than full lexing in arm (a) demonstrates why it cannot be
substituted for an actual time share.

## S1 scanning step

[observed] Arm (b)'s endpoint-cache ablations precompute endpoints outside
timing, then replace the chosen scan with a lookup while leaving traversal
and other token work in place. Separate switches cover identifiers, spaces,
LF search, quoted strings, numbers, templates, and punctuation. The combined
hot-step ablation also suppresses identifier record stores. It retains
counts and last-token state. Ordinary builds do not allocate or consult
these caches. Sources: `arm-b/src/lib.rs`, `arm-b/src/scan.rs`,
`arm-b/measure.py`.

[observed] The endpoint table has 1,451,062 entries of 12 bytes, about
17.4 MB; quoted/number/template/punctuation ablations additionally use an
8-byte scan table, about 11.6 MB. Sources: `End`, `CachedScan`, `prepare_input`.
[inferred] The dependent lookups change cache behaviour and memory bandwidth,
as well as code layout and compiler optimizations. Differences are causal experiments,
not an additive partition. The spaces ablation includes indentation and
vendor lookahead, and the identifier/store ablations include 83 vendor
identifiers. The frozen S1 step excludes vendors. The input contains 94,629
identifier records overall, spanning 553,544 bytes (38.1% of input), of which
94,546 are ordinary identifiers. Sources: accepted-corpus spans and input.

[observed] Historical selected-build step ablations: nine alternating-order
rounds, 301 iterations, 30 warmups, 18:40:12–18:40:57 UTC, one-minute load
4.56–5.90. A positive reduction is time saved relative to the same-round
full baseline. Source: `arm-b/raw/accepted-steps-final.jsonl`.

| Replaced work | Median lex time, µs | Reduction from full |
|---|---:|---:|
| None (full selected build) | 1,425.375 | — |
| Identifier continuation scan | 1,248.208 | 12.4% |
| Spaces scan | 1,497.250 | −5.0% |
| Physical-line LF search | 1,346.458 | 5.5% |
| Identifier stores alone | 1,462.875 | −2.6% |
| Identifier scan + spaces + identifier stores | 1,195.625 | **16.1%** |
| Quoted-string scan | 1,362.375 | 4.4% |
| Number scan/refusal decision | 1,412.458 | 0.9% |
| Template scan | 1,372.333 | 3.7% |
| Punctuation scan (except minus/vendor dispatch) | 1,511.625 | −6.1% |

[inferred] **Identifier continuation is the only isolated step above the
experiment's observed noise/layout floor.** The isolated spaces, stores and
punctuation replacements regress by 5.0%, 2.6% and 6.1%. Against that floor,
LF's 5.5%, strings' 4.4%, templates' 3.7% and numbers' 0.9% do not establish
an individual hot step. The spaces replacement includes leading indentation
as well as intra-line whitespace and vendor lookahead; it did not show
spaces hot. The store replacement got slower and did not show stores hot.

[inferred] The identifier/space/store bundle's 16.1% reduction removes three
operations while changing their cache interactions. It is nonadditive and
does not establish that exact composite step as hottest, an exclusive time
share, or a speedup ceiling. Ordinary identifier continuation remains a
reasonable S1 candidate. If S1 retains the broader provisional step, that
choice needs to be distinguished from what this profile actually identified.
The step comparison instruments arm (b); arm (a)'s broad split above does
not establish a sampled per-token ranking for arm (a).

[observed] All seven endpoint-cache features also passed the complete arm
(b) test suite separately: six tests each, all goldens/dev/generated inputs,
allocation and guard-page checks included. Source: `arm-b/raw/gates.json`
and `arm-b/raw/gate-*.txt`. The combined no-store instrument intentionally
does not promise observable token records.

## Sampling cross-check

[observed] On 2026-10-24 at 18:41:53 UTC, a separately launched preserved
`b-full` binary ran `--bench bench/raw/dev-accepted.cat --iters 10000
--warmup 30`. `/usr/bin/sample 32492 1 1 -file
arm-b/raw/sample-b-final.txt` exited 255: it could not examine that process
and requested `sudo`. The lane terminated only its recorded child PID
32492. Source: `arm-b/raw/sample-attempt.json`.
[inferred] Non-interactive sampling was unavailable under this sandbox; no
sampling-derived call graph or time shares are claimed. `xctrace` and
`dtrace` were not attempted. The checksum pass and ablations provide the
available independent experiments.

## Limits and handoff

[observed] Raw measurement JSONL, temporary-copy build logs, binary snapshots,
and sampling output remain under ignored `arm-b/raw/`. Conclusions and
reproduction instructions are retained here and in `arm-b/NOTES.md`.
The profile introduces no new repository blocking gate and makes no proof
claim. The orchestrator owns registered machine runs, held-out evaluation,
bar selection, and S1 proof work.
