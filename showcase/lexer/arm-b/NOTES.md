# Arm (b): accepted-dev tuning and correctness

[inferred] The orchestrator's corrected lane brief, 2026-10-24: tune on
`bench/raw/dev-accepted.cat`, reserve benchmark held-out inputs, use the
shared harness, record native CPU flags, and leave commits to the orchestrator.

[observed] This report supersedes the previous session's `dev.cat` timings.
The old JSONL files are retained only as invalid evidence under
`raw/invalid-dev-*.jsonl`; none determines the selected implementation or
profile. The one refused dev file suppresses output for most of `dev.cat`.
Sources: the corrected brief and `../bench/README.md`.

## Implementation and integration

[observed] `src/lib.rs` implements the frozen span/refusal ABI using
`lexer_common`'s records, padding, projection, and golden checker.
The ordinary `src/main.rs` calls
`lexer_common::harness_main("b", lexer_arm_b::lex)` directly. Only profiling
instruments prepare endpoint/block caches and select `profile_lex`. The local stand-in and
its feature have been deleted. There are no external crates; `exact_lexer`
is a test-only path dependency.

[observed] The round-3 defaults are `prefix-1,paired-lines,fused`: test one
identifier continuation byte scalarly before a 16-byte NEON scan; find LF
using two independent 16-byte loads per iteration; fuse an identifier and
following `=`, `:`, `,` or `(`, including intervening spaces/tabs, without
another generic dispatch. `==` and `=>` retain generic dispatch. Spaces and short digit
runs use scalar scans. Quoted text uses NEON quote/backslash/LF masks.
Identifier masks include the following-byte letter test for hyphens;
`trailing_zeros()/4` finds the first stopping lane. Padding terminates every
run without a per-byte bounds check. Sources: `src/scan.rs`, `Cargo.toml`.

[inferred] The ordinary contract entry is `lex` alone, including on a fresh
thread. A local uninitialized array holds at most 5,793 `Level` entries
(46,344 bytes including the root). Active non-root levels obey
`D*(D+1)/2 <= n`: every level needs a distinct physical line with at least
its depth in indentation spaces. The input limit rules out depth 5,793.
Only initialized entries are read. This uses CONTRACT.md's existing bound;
it adds no entry precondition and requires no per-thread arena.

[inferred] Each template scan borrows `toks[ntok..]` as aligned `u32` frames.
Before byte `p`, writes use at most `2*p+1` records, leaving at least
`2*(n-p)` records; at most `n-p` template frames are required. Each frame
uses four bytes of a 16-byte record. No output record is emitted until the
scan returns, and writes stay suppressed after a refusal. This is the same
unused-capacity argument documented for arm (a) in CONTRACT.md.

[observed] `prepare_input` and unsafe `profile_lex` are profiling-only
interfaces; the latter explicitly requires matching input preparation.
Ordinary `lex` passes null cache pointers and scanners use their real paths.
Preparation builds valid block masks before quoted/number endpoint scans;
`block-masks` combinations no longer dereference a null mask pointer.
Sources: `src/lib.rs`, `src/scan.rs`, release feature-combination tests.

[inferred] Deferred indentation commits plus epochs replace the ladder's
per-line stack clone and attribute-flag clearing. Refused lines leave the
committed stack unchanged. The epoch increases at most once per physical
line, so it cannot wrap under the input limit. Token stores stop after the
first refusal; all later refusals and the twentieth-refusal consumed count
remain inside lex. Sources: `lex_core`, `CONTRACT.md`.

## Reproduction and inputs

[observed] Commands run from the repository root explicitly set
`RUSTFLAGS='-C target-cpu=native'`. The crate's `.cargo/config.toml` sets the
same flag when Cargo runs from `arm-b/`; Cargo does not discover that file
from the repository root. `measure.py` supplies the flag for **both** Rust
arms. Arm (b) uses release ThinLTO, one codegen unit and debug level 1;
temporary arm (a) profile builds preserve arm (a)'s ordinary Cargo release
profile rather than adding LTO. Sources: manifests, config and `measure.py`.

[observed] Environment: Arm64 macOS (`uname -m`), rustc
`1.99.1 (58cf8f9c3 2026-10-13)`, Node `v26.11.1`, Python `3.9.6`.
The CPU brand query was denied by the sandbox. [confirmed] ccheever's S0/S1
brief, 2026-10-24, identifies this machine (Studio B) as an Apple M5 Ultra. These are unofficial
development-machine measurements, not the registered benchmark result.

[observed] Accepted concatenation: 1,451,061 bytes, 27,914 LF bytes,
259,741 tokens, zero refusals, complete consumption; SHA-256
`eb0a89da0b4ae5c1847d8e9d2260e8cacfdbb8f00dab2a3fd031b54e087d470b`.
All corrected concatenation measurements assert zero refusals and full
consumption. Sources: `raw/accepted-*.jsonl`, shared `--spans` output.
No benchmark held-out file was read, lexed, or timed in this resumed lane.

[observed] `measure.py` times only the fixed accepted-dev concatenation,
per-file dev directory, and (in round 3's matrix mode) the ladder input. It logs UTC, all three load averages,
the input and binary SHA-256, flags, and shared harness fields. Variants run
forward/reverse on alternating rounds; binary snapshots stay in ignored
`raw/*-bins/`. Ordinary tuning variants must match accepted-corpus spans
before timing. Raw output paths are restricted to `arm-b/raw/`.

## Tuning log

[observed] Each entry below is the median of the per-run medians; MB/s is
decimal bytes consumed per second. All measurements use `dev-accepted.cat`.
Sources: `raw/accepted-r1.jsonl` (3 rounds, 151 iterations, 30 warmups),
`accepted-r2.jsonl` (7 × 251), `accepted-r3.jsonl` (9 × 251), and
`accepted-r4.jsonl` (11 × 401). Rounds 2–4 also use 30 warmups.
One-minute load ranges were respectively 2.80–3.03, 2.50–3.02, 2.90–3.00,
and 4.20–4.74. Small differences are not precision
claims.

| Idea | Before → after MB/s, same round | Decision |
|---|---:|---|
| Pure scalar scanning (R1) | NEON base 774.9 → 624.9 | Drop |
| 64-byte sequential LF scan (R1) | 774.9 → 775.2 | No reliable gain; drop |
| Four scalar identifier bytes, scalar spaces/digits (R1) | 774.9 → 924.6 | Keep idea; shorten prefix |
| One / two / eight scalar identifier bytes (R1) | four: 924.6 → 950.4 / 950.0 / 837.4 | One kept; two close; eight dropped |
| Stop at hyphen then inspect next byte (R1; R3) | 924.6 → 928.7; 981.1 → 967.0 | Retest loses; drop |
| Table for two-byte punctuation (R1) | 924.6 → 883.0 | Drop |
| Explicit NEON record store (R1; R3) | 924.6 → 919.8; 981.1 → 964.4 | Drop |
| Hyphen + punctuation table + wide store (R1) | 924.6 → 871.6 | Drop |
| Precompute five masks per 16 bytes (R1) | 774.9 → 728.9; short-prefix 924.6 → 723.2 | Drop |
| Table for scalar continuation bytes (R1) | 924.6 → 920.5 | Drop |
| Vector spaces / vector digits (R1) | 924.6 → 809.7 / 907.2 | Drop |
| Start-byte dispatch table (R1) | no-prefix 774.9 → 779.4; prefix-two 950.0 → 951.3; prefix-four 924.6 → 923.3 | Retest |
| One versus two continuation bytes (R3) | one 981.1; two 972.4 | One selected |
| Dispatch with one continuation byte (R3; R4) | 981.1 → 984.4; 933.5 → 933.5 | Near tie; simpler arithmetic selected |
| Dedicated identifier branch (R3) | prefix-one 981.1 → 950.2; prefix-two 972.4 → 944.2 | Drop |
| Two independent LF loads (R2, prefix-two + dispatch) | 957.0 → 993.7 | Retest without dispatch |
| Dedicated identifier branch + paired LF (R2) | 957.0 → 961.7 | Slower than paired LF alone; drop |
| Paired LF with selected prefix (R4) | 933.5 → 946.2 | Keep |
| 64-byte sequential LF with selected prefix (R3; R4) | 981.1 → 975.4; 933.5 → 935.4 | Paired loads win; drop |

[observed] Final R4 medians: one-byte prefix 1,554,375 ns, dispatch
1,554,459 ns, paired LF 1,533,584 ns, sequential-wide LF 1,551,209 ns.
Paired LF improves the primary concatenated workload by 1.34% against the
same-round one-byte baseline. Source: `raw/accepted-r4.jsonl`.

[observed] Secondary per-file measurements include all 310 dev files,
including the one refused file, which is processed separately and therefore
does not suppress other files' token stores. In the final 5 × 151-iteration
run (5 warmups/file; load 2.62–2.77), sums of each file's median across rounds
were 974,546 ns (one-byte), 983,341 ns (paired LF), 1,018,852 ns (dispatch).
Thus paired LF is 0.90% slower on this secondary check; the primary accepted
concatenation determines the default. Earlier 3 × 101 per-file runs put
dispatch within 0.83% of one-byte, with rounds disagreeing on the winner.
Sources: `raw/accepted-per-file*.jsonl`.

[inferred] These small scan/layout wins are machine- and workload-sensitive.
The feature switches retain dropped variants for reproduction; they are
disabled by default. No PGO, external crate, or held-out tuning was used.

## Validation commands and results

[observed] All commands below were run with native CPU flags where they
compile Rust.

```sh
RUSTFLAGS='-C target-cpu=native' cargo test --release --manifest-path showcase/lexer/arm-b/Cargo.toml -- --nocapture
RUSTFLAGS='-C target-cpu=native' cargo build --release --manifest-path showcase/lexer/arm-a/Cargo.toml
RUSTFLAGS='-C target-cpu=native' cargo build --release --manifest-path showcase/lexer/arm-b/Cargo.toml
node showcase/lexer/bench/same-spans.mjs showcase/lexer/arm-a/target/release/lexer_arm_a showcase/lexer/arm-b/target/release/lexer_arm_b
```

[observed] Selected-build tests: 6 passed, zero failures; shared projection
matches all 23 public + 9 withheld fixtures; 310 dev files match the ladder
records; 87,615 differential cases pass (20,000 seeded mutations, 1,161
block-boundary/refusal cases, 18 deep-indent cases, 6 long-line/template
cases, and 66,430 exhaustive short inputs). Canary checks cover both output
buffers and consumed counts. Exactly zero alloc/realloc calls occur inside
lex on 343 inputs (32 fixtures, the accepted concatenation, 310 dev files).
The guard-page test passes 2,570 inputs across vector alignments. The
classifier checksum matches the scalar six-class calculation on 1,025
lengths covering all byte values. Sources: `src/tests.rs`, test output.

[observed] The shared cross-arm checker reports 310 files, 2 arms,
0 differing files, 0 execution failures, including the refusal file.

[observed] Additional validation commands:

```sh
# Each feature in this list was tested independently, collecting all exits:
# ablate-ident ablate-space ablate-line ablate-quoted ablate-number ablate-template ablate-punct
RUSTFLAGS='-C target-cpu=native' cargo test --release --manifest-path showcase/lexer/arm-b/Cargo.toml --lib --features FEATURE -- --nocapture
RUSTFLAGS='-C target-cpu=native' cargo test --release --manifest-path showcase/lexer/common/Cargo.toml -- --nocapture
node showcase/lexer/bench/same-spans.mjs showcase/lexer/arm-a/target/release/lexer_arm_a showcase/lexer/arm-b/raw/accepted-profile-final-bins/a-full showcase/lexer/arm-b/raw/accepted-profile-final-bins/b-full
npm run check
```

[observed] All seven cache-feature suites pass all six tests independently,
including their shared goldens and differential corpus. Common: 3 unit tests
and 1 integration test pass, 2 opt-in tests remain ignored; 12,234 directed
number literals have zero disagreements, and the bound check covers 112,217
accepted plus 187,548 refused cases. The corpus aggregate test, which would
visit benchmark held-out inputs, was not run. The three-binary span command
reports all 310 dev files identical: ordinary arm (a), instrumented full
arm (a), and selected full arm (b). Sources: `raw/gates.json`, `raw/gate-*.txt`,
command output.

[observed] `npm run check` passed: all budget categories, 22/22 caps tests,
issue format, and LLP validation (127 documents, 534 refs, zero errors and
unchecked refs). It completed in 3.96 s before final report additions.
Tracked-file budget checks cannot fully inspect this untracked lane; the
orchestrator must rerun after adding the files. The largest new source is
727 lines. No index write was attempted.

[observed] Measurement commands, all run with stdout/build logs under `raw/`:

```sh
python3 showcase/lexer/arm-b/measure.py tune --iters 151 --rounds 3 --variants 'base=,scalar=scalar,wide=wide-lines,short=short-scalar,hyphen=short-scalar+hyphen-stop,lookup=short-scalar+lookup-punct,store=short-scalar+wide-store,combined=short-scalar+hyphen-stop+lookup-punct+wide-store,block=block-masks,shortblock=short-scalar+block-masks,prefix1=prefix-1,prefix2=prefix-2,prefix8=prefix-8,table=short-scalar+scalar-table,vectorws=short-scalar+vector-spaces,vectordigit=short-scalar+vector-digits,dispatch2=prefix-2+dispatch-table,dispatch4=short-scalar+dispatch-table,dispatch=dispatch-table' --log showcase/lexer/arm-b/raw/accepted-r1.jsonl
python3 showcase/lexer/arm-b/measure.py tune --iters 251 --rounds 7 --variants 'p1=prefix-1,p2=prefix-2,d2=prefix-2+dispatch-table,p1hyphen=prefix-1+hyphen-stop,p2hyphen=prefix-2+hyphen-stop,d1=prefix-1+dispatch-table,hot=prefix-2+dispatch-table+hot-ident,paired=prefix-2+dispatch-table+paired-lines,hotpaired=prefix-2+dispatch-table+hot-ident+paired-lines' --log showcase/lexer/arm-b/raw/accepted-r2.jsonl
python3 showcase/lexer/arm-b/measure.py tune --iters 251 --rounds 9 --variants 'p1=prefix-1,p2=prefix-2,d1=prefix-1+dispatch-table,h1=prefix-1+hot-ident,h2=prefix-2+hot-ident,hyphen=prefix-1+hyphen-stop,wide=prefix-1+wide-lines,store=prefix-1+wide-store' --log showcase/lexer/arm-b/raw/accepted-r3.jsonl
python3 showcase/lexer/arm-b/measure.py tune --iters 401 --rounds 11 --variants 'p1=prefix-1,d1=prefix-1+dispatch-table,paired=prefix-1+paired-lines,wide=prefix-1+wide-lines' --log showcase/lexer/arm-b/raw/accepted-r4.jsonl
python3 showcase/lexer/arm-b/measure.py per-file --iters 101 --rounds 3 --variants 'p1=prefix-1,d1=prefix-1+dispatch-table,d2=prefix-2+dispatch-table,base=' --log showcase/lexer/arm-b/raw/accepted-per-file.jsonl
python3 showcase/lexer/arm-b/measure.py per-file --iters 151 --rounds 5 --variants 'p1=prefix-1,paired=prefix-1+paired-lines,d1=prefix-1+dispatch-table' --log showcase/lexer/arm-b/raw/accepted-per-file-final.jsonl
python3 showcase/lexer/arm-b/measure.py profile --iters 301 --rounds 7 --log showcase/lexer/arm-b/raw/accepted-profile.jsonl
python3 showcase/lexer/arm-b/measure.py profile --iters 301 --rounds 9 --log showcase/lexer/arm-b/raw/accepted-profile-final.jsonl
python3 showcase/lexer/arm-b/measure.py tune --iters 301 --rounds 7 --variants 'full=prefix-1,no-ident=prefix-1+ablate-ident,no-space=prefix-1+ablate-space,no-lines=prefix-1+ablate-line,no-ident-store=prefix-1+no-ident-output,no-hotstep=prefix-1+ablate-ident+ablate-space+no-ident-output,no-quoted=prefix-1+ablate-quoted,no-number=prefix-1+ablate-number,no-template=prefix-1+ablate-template,no-punct=prefix-1+ablate-punct' --log showcase/lexer/arm-b/raw/accepted-steps.jsonl
python3 showcase/lexer/arm-b/measure.py tune --iters 301 --rounds 9 --variants 'full=prefix-1+paired-lines,no-ident=prefix-1+paired-lines+ablate-ident,no-space=prefix-1+paired-lines+ablate-space,no-lines=prefix-1+paired-lines+ablate-line,no-ident-store=prefix-1+paired-lines+no-ident-output,no-hotstep=prefix-1+paired-lines+ablate-ident+ablate-space+no-ident-output,no-quoted=prefix-1+paired-lines+ablate-quoted,no-number=prefix-1+paired-lines+ablate-number,no-template=prefix-1+paired-lines+ablate-template,no-punct=prefix-1+paired-lines+ablate-punct' --log showcase/lexer/arm-b/raw/accepted-steps-final.jsonl
```

[observed] All ten measurement commands exited successfully; 19 + 9 + 8 + 4
ordinary tuning variants were measured in R1–R4, respectively. The final
profile and step runs each contain 90 rows. The preliminary profile's
synthetic classifier workloads were not matched and are superseded by the
final matched six-class pass. The final three-way estimate is about
82.0% scanning/control, 14.6% serial state, 3.3% stores for arm (b), and
83.3%, 14.1%, 2.5% for arm (a). The full dev run reports 1,014.3 MB/s versus
544.8 MB/s. The final hot-step ablation saves 16.1%, more than the other
tested scanning paths. See `../PROFILE.md` for attribution limits and ranges.

[observed] `/usr/bin/sample 32492 1 1 -file
showcase/lexer/arm-b/raw/sample-b-final.txt` could not examine the lane's
running accepted-corpus benchmark child (exit 255; 18:41:53 UTC). No sampling
call graph was obtained and no elevated retry was made. Only that recorded
child was terminated. Source: `raw/sample-attempt.json`.

[observed] Final handoff commands `cargo fmt --manifest-path
showcase/lexer/arm-b/Cargo.toml -- --check` and a Python `compile()` of
`measure.py` both pass. An explicit source-line count confirms the 727-line
maximum. The ordinary default-feature release binary was rebuilt with
native flags after all experiments, then checked again with `same-spans.mjs`
(310 files, zero differences). Its one-call smoke command was
`showcase/lexer/arm-b/target/release/lexer_arm_b --bench
showcase/lexer/bench/raw/dev-accepted.cat --iters 1 --warmup 0`: full
1,451,061-byte consumption, 259,741 tokens, zero refusals. That cold single
call is an output smoke check, excluded from performance conclusions.

## Scope, decisions, and limitations

[observed] Arm (b), its requested gates and the S0 profile are this lane's
deliverables. The profile and S1 recommendation are in `../PROFILE.md`.
Raw data and executable snapshots are ignored. No git index, commit, other
lane source, contract, corpus, or shared harness was changed.

[observed] Lane files for the orchestrator to add: `Cargo.toml`,
`Cargo.lock`, `.cargo/config.toml`, `.gitignore`, `measure.py`,
`src/lib.rs`, `src/scan.rs`, `src/main.rs`, `src/tests.rs`, `NOTES.md`,
and `../PROFILE.md`. The crate/config/lock/source files and runner were
recovered from the interrupted session; the notes, profile and ignore file
are new. `src/stand_in.rs` was removed. Previous loose measurement files
and sampling output were moved under `raw/`; no loose JSONL remains in
the crate directory.

[inferred] Choices not dictated by the brief: thread-local arena integration;
epoch-based indentation recovery; scalar-prefix length; paired LF scans;
retaining Cargo switches for rejected variants; temporary copies for arm (a)
instrumentation; symmetric two-order attribution for state/output; resolving
near ties in favor of the simpler implementation and the primary workload.
The former scratch-preparation requirement was removed in round 3 below. Allocation, guard-page and differential tests are evidence, not a
proof of safety on every input. Official machine runs and S1 proof work
remain with the orchestrator.

## UTC milestones

[observed] Wall-clock stamps from `date -u` and UTC measurement rows:

| Milestone | UTC on 2026-10-24 |
|---|---|
| Resumed lane start | 18:26:56 |
| First correct arm after shared-harness migration, recorded by | 18:28:41 |
| Goldens + all dev spans identical to arm (a) | 18:28:51 |
| R1 broad accepted-dev retest complete | 18:29:37 |
| R2 prefix/dispatch/new scans complete | 18:30:28 |
| R3 close candidates complete | 18:31:35 |
| First per-file secondary check complete | 18:32:06 |
| Preliminary profile complete | 18:33:42 |
| Preliminary step ablations complete | 18:35:01 |
| R4 paired-LF confirmation complete | 18:35:55 |
| Selected-build gates complete | 18:37:09 |
| Final per-file check complete | 18:37:51 |
| Final matched classifier/profile matrix complete | 18:39:24 |
| Final selected-build step ablations complete | 18:40:57 |
| Sampling attempted; unavailable | 18:41:53 |
| Profile done; cache gates and three-binary identity complete | 18:42:02 |
| Ordinary release binary restored, dev identity and one-call output smoke pass | 18:43:49 |
| Formatting, Python syntax and explicit source-cap checks complete | 18:44:07 |

[observed] The previous interrupted session's surviving raw tuning records
span 18:11:16–18:26:13; an earlier start/first-correct timestamp was not
recoverable from its files. This report does not invent those stamps.

[observed] Final `npm run check` after report additions passed; all budget,
caps-test, issue, and LLP validations are green. Source: `raw/npm-check-final.txt`.

| Final milestone | UTC |
|---|---|
| End; final repository check passed | 2026-10-24T18:44:46Z |


## Round 3: review fixes and tuning

[inferred] The orchestrator's round-3 brief, 2026-10-24, from two blind
reviews (Sol, Grok), requires the ordinary
`lex` entry alone, safe feature combinations, all three input shapes for
tuning, and narrower profile conclusions. Both local review files were read
and deleted; neither is part of this handoff.

[observed] The preparation requirement and mask-pointer defect are fixed as
described above. Ordinary `lex` never consults thread-local storage.
`profile_lex` is explicitly a different, unsafe profiling instrument with
matching-preparation requirements. Both default and
`block-masks,ablate-number,ablate-quoted` release suites passed seven tests
at the fixes milestone (19:16:53 UTC), including the fresh-thread entry test.

[inferred] Selection weights the accepted concatenation, per-file geometric
mean, and ladder input equally using the geometric mean of their speed
ratios. This rule was not specified by the brief; it keeps a large-file win
from silently overriding losses on the other shapes. Near ties get a
second alternating-order pass before selection.

[observed] Round 3's matrix mode uses 301 timed samples for concatenation
and ladder (30 warmups), and 51 for each of 310 dev files (5 warmups).
The shared harness batches short-file calls to at least 200 microseconds per
sample. Five forward/reverse rounds visit every shape for every variant.
The per-file column is the geometric mean of each file's median time across
rounds. All measurement rows retain consumed bytes, refusals, UTC, all three
load averages, native flags, input hashes and executable hashes.
Sources: `measure.py`, `raw/r3-matrix.jsonl`.

[observed] The first streaming prototype and the first register-space
prototype each failed the guard test: indentation scanning had not clamped
the position to the trimmed line end on whitespace-only input. Both were
corrected within their fix loop and passed the full seven-test suite before
the serial matrix. Preliminary `r3-stream`/`r3-lf` runs overlapped for part of
their duration and are superseded by the serial matrix; no selection uses
them. The serial matrix runs one benchmark process at a time.

[observed] PROFILE.md retains its historical raw measurements and ranges,
but corrects the conclusions: scan ≫ state ≫ output; shares depend on
layout; identifier continuation is the only isolated step above the
noise/layout floor. Neither spaces nor identifier stores was shown hot.
The 17.4 MB endpoint table and, for some ablations, 11.6 MB scan table change
cache behaviour. These numbers do not set a ceiling or a verification budget.
Source: `../PROFILE.md` and the reviewed ablation method.

[observed] `xcrun llvm-objdump --disassemble --demangle
raw/r3-matrix-bins/stream` confirms the streaming candidate actually keeps
masks in registers on its common path: identifier stop mask in `x27`, space
stop mask in `x22`, LF mask in `x19`, base in `x25`; one `ldr q0` loads a
new 16-byte block, followed by a scalar byte for hyphen boundary lookahead.
The cache-hit path shifts the retained mask rather than reloading bytes.
Source: `raw/r3-stream.asm`, `lexer_arm_b::lex` at `0x10000cca4` onward.
[inferred] The measured loss therefore rejects this implementation of
register reuse, not merely the older memory-backed block prepass. It does
not establish a general ceiling for register-mask designs.

[observed] PGO was attempted without network access. `rustup component list
--installed` contains no LLVM tools component; `xcrun --find llvm-profdata`
finds Xcode's Apple LLVM 21 tool, while `rustc -vV` reports LLVM 23.1.1.
The separate CommandLineTools copy is also Apple LLVM 21. Both reject the
instrumented Rust profile: raw format version 11, expected version 10.
Source: `raw/r3-pgo.json`, `raw/r3-pgo-probe-merge.txt`,
`raw/r3-pgo-clt-merge.txt`, local tool-version commands.

[observed] Exact PGO probe, run from the repository root: the ephemeral
runner `raw/r3-pgo.py` sets `CARGO_TARGET_DIR` to the absolute
`arm-b/raw/r3-pgo-gen-target` and `RUSTFLAGS` to
`-C target-cpu=native -C profile-generate=ABS/arm-b/raw/r3-pgo-profraw`, then
runs `cargo build --release --manifest-path showcase/lexer/arm-b/Cargo.toml
--no-default-features --features prefix-1,fused,paired-lines`.
It invokes that binary once with `--spans
showcase/lexer/bench/raw/dev-accepted.cat`, discarding stdout and setting
`LLVM_PROFILE_FILE=ABS/arm-b/raw/r3-pgo-profraw/%m-%p.profraw`.
`xcrun llvm-profdata merge -o ABS/arm-b/raw/r3-pgo.profdata
ABS/arm-b/raw/r3-pgo-profraw/*.profraw` fails with the format mismatch.
The CLT merge retry fails identically. No profile-use build or PGO timing was
possible; training stopped at this dev-only probe. No held-out input was
read, and no tool was installed or downloaded.

[observed] Documentation discrepancy for the orchestrator: LLP 0002.003
§11.1–11.2 still repeats the older profile's exact-share/composite-hot-step
interpretation and derives part of the registered bar from it. The corrected
PROFILE.md does not support those specific claims. This lane does not change
registered bars; their rationale needs reconciliation by the orchestrator.
The stage record's bump-arena description is also historical after this fix.

### Three-input tuning table

[observed] Times below are microseconds per lex call; lower is better. The
middle column is the geometric mean of the 310 per-file median times, not a
sum of file times. Before/after values are from the same alternating-order
experiment. “Kept” means selected in the ordinary default build; disabled
experimental feature switches remain available for reproduction.
Sources: `raw/r3-matrix.jsonl` (5 rounds), `raw/r3-confirm.jsonl` (7),
`raw/r3-filter-final.jsonl` (9).

| Idea | Accepted cat before → after, µs | Dev-file GM before → after, µs | Ladder before → after, µs | Kept? |
|---|---:|---:|---:|---|
| Mandatory scratch fixes | 1464.625 → 1457.583 | 1.038 → 1.040 | 422.042 → 420.917 | Yes (required) |
| 3: streaming 16-byte masks | 1471.750 → 1841.875 | 1.028 → 1.239 | 426.333 → 570.959 | No |
| 3: line-head id/space/LF masks | 1471.750 → 1741.292 | 1.028 → 1.039 | 426.333 → 478.750 | No |
| 3: line-head id/LF masks | 1471.750 → 1666.042 | 1.028 → 1.059 | 426.333 → 455.416 | No |
| 4: common sequence fusion | 1471.750 → 1443.791 | 1.028 → 0.978 | 426.333 → 394.833 | Yes |
| 5: paired LF with fusion | 1451.500 → 1387.791 | 0.965 → 0.950 | 389.167 → 385.875 | Yes |
| 6: two-byte vendor filter with fusion/paired LF | 1364.792 → 1357.208 | 0.938 → 0.941 | 383.458 → 383.333 | No (tie) |
| 7: PGO | unavailable | unavailable | unavailable | No compatible local merger |

[inferred] The filter's final equal-shape combined gain is only 0.09%, with
a 0.32% per-file loss; that is a layout/noise tie. The simpler path remains
the default. Fusion is the clear source-level win. Paired LF is retained
because its confirmation **with fusion enabled** improves all three shapes,
including the per-file mean; the earlier no-fusion per-file loss is not
silently ignored. No claim is made that the rejected mask designs exhaust
the possible designs or that this comparator is a ceiling.

[observed] Valid serial tuning windows and one-minute load ranges:
`r3-matrix`: 19:23:04–19:27:49 UTC, 3.12–4.52;
`r3-confirm`: 19:28:05–19:31:07, 2.96–4.44;
`r3-filter-final`: 19:32:41–19:35:06, 3.05–7.46.
These are unofficial Studio B measurements; Studio A re-recording remains
with the orchestrator. All complete-input measurements report full
consumption, 259,741 accepted-cat tokens or 113,601 ladder tokens, zero
refusals; each per-file round has exactly one refused dev file.

### Default-build outcome and verification

[observed] The actual default build (`prefix-1,paired-lines,fused`) was
compared with the preserved pre-review default binary in a final matched
five-round run, 401 aggregate/ladder samples and 71 per-file samples.
The accepted-cat time is 1,425.417 → 1,388.167 µs (2.68% faster), per-file
GM is 1.016050 → 0.936180 µs (8.53% faster), and ladder is
413.000 → 376.916 µs (9.57% faster). Accepted-cat throughput is
1,018.0 → 1,045.3 MB/s. Window: 19:35:31–19:36:53 UTC; one-minute load
2.21–3.03. Sources: `raw/r3-final.jsonl`, executable snapshots in
`raw/r3-final-bins/`. These are not substitutes for the Studio A recording.

[observed] Reproduction commands from the repository root (all measurement
commands exited 0):

```sh
python3 showcase/lexer/arm-b/measure.py matrix --iters 301 --file-iters 51 --rounds 5 --variants 'old=@showcase/lexer/arm-b/raw/round3-baseline-src/target/release/lexer_arm_b,paired=prefix-1+paired-lines,single=prefix-1,stream=prefix-1+stream-lines,register=prefix-1+register-masks,ident=prefix-1+register-ident,fused=prefix-1+fused,vendor=prefix-1+vendor-filter,both=prefix-1+fused+vendor-filter' --log showcase/lexer/arm-b/raw/r3-matrix.jsonl
python3 showcase/lexer/arm-b/measure.py matrix --iters 401 --file-iters 51 --rounds 7 --variants 'fused=prefix-1+fused,paired=prefix-1+fused+paired-lines,filter=prefix-1+fused+vendor-filter,filterpaired=prefix-1+fused+vendor-filter+paired-lines' --log showcase/lexer/arm-b/raw/r3-confirm.jsonl
python3 showcase/lexer/arm-b/measure.py matrix --iters 401 --file-iters 71 --rounds 9 --variants 'paired=prefix-1+fused+paired-lines,filterpaired=prefix-1+fused+paired-lines+vendor-filter' --log showcase/lexer/arm-b/raw/r3-filter-final.jsonl
python3 showcase/lexer/arm-b/measure.py matrix --iters 401 --file-iters 71 --rounds 5 --binaries 'old=showcase/lexer/arm-b/raw/round3-baseline-src/target/release/lexer_arm_b,final=showcase/lexer/arm-b/target/release/lexer_arm_b' --log showcase/lexer/arm-b/raw/r3-final.jsonl
```

[observed] The preserved old binary was rebuilt from the pre-edit `lib.rs`
and `scan.rs` snapshots with the original manifest settings and a main that
prepares scratch before the shared harness. This is a timing baseline, not
an endorsement of its former entry precondition. Preliminary LF/stream
commands are recorded in the tool transcript and `raw/r3-lf.txt` /
`raw/r3-stream.txt`; their overlapping timings do not enter the table.

[observed] Final verification commands, all Rust commands with
`RUSTFLAGS='-C target-cpu=native'`, all exits 0 unless explicitly stated:

```sh
cargo test --release --manifest-path showcase/lexer/arm-b/Cargo.toml --lib -- --nocapture
# Repeat with --features block-masks,FEATURE for each of:
# ablate-ident ablate-space ablate-line ablate-quoted ablate-number ablate-template ablate-punct
# Combined test: all seven caches, block-masks and all conforming tuning switches:
cargo test --release --manifest-path showcase/lexer/arm-b/Cargo.toml --lib --features block-masks,stream-lines,register-masks,register-ident,scalar,wide-lines,short-scalar,hyphen-stop,lookup-punct,wide-store,prefix-2,prefix-8,scalar-table,vector-spaces,vector-digits,dispatch-table,hot-ident,vendor-filter,ablate-ident,ablate-space,ablate-line,ablate-quoted,ablate-number,ablate-template,ablate-punct -- --nocapture
cargo test --release --manifest-path showcase/lexer/common/Cargo.toml -- --nocapture
cargo build --release --manifest-path showcase/lexer/arm-b/Cargo.toml --all-features
cargo build --release --manifest-path showcase/lexer/arm-b/Cargo.toml
cargo build --release --manifest-path showcase/lexer/arm-a/Cargo.toml
cargo build -p laser-cli
cargo build --release --manifest-path showcase/lexer/arm-c/Cargo.toml
node showcase/lexer/bench/same-spans.mjs showcase/lexer/arm-a/target/release/lexer_arm_a showcase/lexer/arm-b/target/release/lexer_arm_b showcase/lexer/arm-c/target/release/arm-c-O3 showcase/lexer/arm-c/target/release/arm-c-O0
cargo fmt --manifest-path showcase/lexer/arm-b/Cargo.toml -- --check
# Python compile() of measure.py; no bytecode/artifact write.
git diff --check
npm run check
```

[observed] Default plus eight feature-safety suites: seven tests each,
63 passing test executions, including 32/32 goldens, 310 dev files,
87,615 generated/differential cases, 2,570 guard-page inputs, all-byte
classifier checks over 1,025 lengths, fresh-thread unprepared entry, and
zero allocations/reallocations on 343 inputs per suite. The previously
unsafe block+quoted+number combination also passed directly at the fixes
milestone. Common: 4 unit tests and 1 integration test pass, 2 opt-in tests
remain ignored; 12,234 directed threshold literals plus 216 exponent-cap
literals have zero disagreements; token bounds cover 112,217 accepted and
187,548 refused inputs. The ignored aggregate test was not run because it
would access benchmark held-out data. Four-arm span identity: 310 files,
zero differences or execution failures. The all-feature build, restoration
of the ordinary binary, formatting, Python syntax and diff checks pass.
Sources: `raw/r3-gates.json`, `raw/r3-gate-*.txt`, command output.

[observed] Source changes: `src/lib.rs`, `src/scan.rs`, `src/main.rs`,
`src/tests.rs`, `Cargo.toml`, `measure.py`, `NOTES.md`, and `../PROFILE.md`.
Created artifacts are ignored raw logs, source/executable snapshots,
profiling data and temporary gate/PGO drivers under `raw/`; no new tracked
file or process apparatus was introduced. No git index operation, commit,
remote access, subagent, or benchmark held-out access occurred. The source
file maximum is below 1,500 lines. The orchestrator owns committing and the
Studio A recording.

[inferred] Decisions beyond the brief: separate unsafe profiling entry from
ordinary lex; use a 5,793-entry local level stack and token-tail u32 frames;
validate UTF-8 in safe prepare_input; preserve disabled experiments for
reproduction; weight the three shapes equally; resolve the filter tie in
favour of the simpler path; retain paired LF only after testing its fusion
interaction. Open: compatible local PGO tooling, the official re-recording,
and reconciliation of LLP 0002.003's historical bar rationale. No ceiling or
optimality claim is made. Items 1–6 and 8 are completed; item 7 is skipped
with the locally reproduced tool incompatibility above.

### Round-3 UTC milestones

[observed] Wall-clock stamps from `date -u` (2026-10-24):

| Milestone | UTC |
|---|---|
| Start; rules and reviews | 19:14:12 |
| Fixes 1–2 pass | 19:16:53 |
| Profile conclusions rewritten | 19:22:33 |
| Ideas 3 and 4 measured on all three shapes | 19:27:59 |
| Idea 5 confirmed with fusion on all three shapes | 19:31:24 |
| Idea 7 local PGO incompatibility confirmed | 19:33:42 |
| Idea 6 final focused comparison; defaults selected | 19:35:19 |
| Final default-vs-original three-shape run reported | 19:38:14 |
| Goldens, differential/allocation, feature and four-arm gates pass | 19:37:55 |
| Formatting, Python syntax and diff checks pass | 19:38:39 |

[observed] Repository-check outcome and end stamp are in the final report;
its full stdout is retained as `raw/r3-npm-check.txt`.
