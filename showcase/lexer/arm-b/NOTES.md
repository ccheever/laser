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
`src/main.rs` prepares scratch, then calls
`lexer_common::harness_main("b", lexer_arm_b::lex)`. The local stand-in and
its feature have been deleted. There are no external crates; `exact_lexer`
is a test-only path dependency.

[observed] The selected defaults are `prefix-1,paired-lines`: test one
identifier continuation byte scalarly before a 16-byte NEON scan; find LF
using two independent 16-byte loads per iteration. Spaces and short digit
runs use scalar scans. Quoted text uses NEON quote/backslash/LF masks.
Identifier masks include the following-byte letter test for hyphens;
`trailing_zeros()/4` finds the first stopping lane. Padding terminates every
run without a per-byte bounds check. Sources: `src/scan.rs`, `Cargo.toml`.

[inferred] Scratch uses an explicitly prepared, thread-local bump arena
because the fixed `LexFn` ABI has no context argument. **Library callers
must call `prepare(max_n)` on their calling thread before `lex`.** The CLI
does this before the shared harness. Ordinary preparation reserves about
`16*n + 160` bytes; no endpoint cache exists in an ordinary build.
Each lex call resets the bump offset and initializes only used stack slots.
The arena owns indentation levels and template frames. Its private typed
allocations have alignment at most eight, matching the backing `u64` storage.
Sources: `Arena`, `prepare`, `lex` in `src/lib.rs`.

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

[observed] `measure.py` accepts only the fixed accepted-dev concatenation or
per-file dev directory as timing inputs. It logs UTC, all three load averages,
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
The scratch-preparation requirement must be preserved by future library
callers. Allocation, guard-page and differential tests are evidence, not a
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
