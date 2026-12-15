# Declaration parser audit response

Both reviews examined the nine paths in coverage.csv. The numbering below starts with the later review (AUDIT.md). The earlier review (AUDIT-2.md) used different numbers for the first three findings. All nine bodies are removed in the scratch integration copy. The collections file retains its tests and the Rust projection of the K direction table. The other parser groups still supply their own productions.

## 1. Redirect status (also earlier 1)

The conversion already saturated like Rust. The focused cases missed overflow, so removing saturation (A6) or storing zero (M5b) produced no disagreement. The focused corpus now includes both redirect paths, negative and fractional inputs, 0, 1, 4294967294, 4294967295, 4294967296, 5000000000 and 1e300. The direct regression includes the reviewer's `redirect "/x" -> home status=5000000000`. Rust and K both return 4294967295. The generated route cases also vary this field. The exports `redirect_wrap` and `redirect_zero` in oracle/semantic.py must fail a Wasm value comparison.

## 2. Clean checkout and Apple linking

The later reviewer saw an Apple linker failure with thin-LTO Rust libraries and verified the workaround on arm64. check.sh now exports `CARGO_PROFILE_RELEASE_LTO=off` before invoking Cargo, including the release build that feeds standalone rustc. Artifact messages give the rlib names and transitive search paths. The fresh run here was on Linux x86-64. I could not independently rerun the Apple linker.

## 3. No progress and Rust fallback

A successful member must advance the cursor. K returns status 403 at the stalled member and the adapter propagates a diagnostic. oracle/drivers.py injects `Ok(())` into tool, parses a component containing it and checks for the progress error and an answer difference. Both focused and full-corpus drivers have timeouts.

The differential copy counts completed K calls by operation. Every generated comparison requires a new call to the expected operation. oracle/bypasses.py runs two faults for each of the 20 methods. An early return must produce an answer mismatch (42). Substituting the correct Rust answer without calling K must trip the call counter (43). A hang, crash or unrelated failure cannot satisfy either test. The integrated Cargo copy has no fault switches.

## 4. Replay cost (also earlier 4)

Previously every child caused a restart at the beginning of the declaration. Nested calls also packed the remaining tokens repeatedly. The adapter now shares immutable token and spelling storage per parser and indexes authored spans once. Three-token lookahead avoids building a source line table for numbers. The `cs_decl_step` ABI borrows already validated text and saves a 32-word checkpoint in caller storage. K resumes the unfinished item with its previous cursor, reply offset, row header and list tails. This covers routes, component and members sections, actions, property lines, provisions, task options and resource contexts. The first call and any retry after exhaustion use zeroed state. Standalone `cs_decl_parse` still checks UTF-8 and produces a result from scratch.

oracle/scale.rs checks the full observation against Rust at 250, 500, 1000, 2000 and 4000 items. It bounds token packing, cursor advances and ABI calls independently of wall time. oracle/wasm.js compares both entry points with the same frozen rows and diagnostics. It also checks short or inconsistent state loans. The elapsed times include lexing, the adapter, sibling calls and result formatting on a shared machine.

The sequence probe uses `sequence s mount` with `play(tracks, opt0=1, …)` at the same five sizes. It uses one child for the entire call. Doubling a short loan still causes a retry. The tests bound the measured shapes and do not claim linear time for all grammar paths. For example, parameter duplicate checks still scan previous parameters as in Rust.

## 5. End-of-stream lookup (also earlier 5)

I added the direct call `observe("view_write_error", "naïve.other", 395459138)` before changing the implementation. It reproduced the abort with `lookup diagnostic` (exit 134). Cursor equality with the token count is now allowed for the prior-token lookup. A greater index is rejected. When there is no replacement diagnostic the adapter returns the original error. The regression compares the exact Rust result, including `syntax-method-call`, message `test` and span 1:1-3. oracle/replay.lsrk checks the cursor below, at and above the limit. The collections row is complete with this fix.

## Earlier 2. Property frame refusal

M3 disabled the refusal of a writes frame under `always`. The focused corpus includes `always "p"` followed by `writes none` and its permitted `after clock` counterpart, plus other frame and predicate lines. These are also private regression inputs. A dedicated semantic mutation now has to fail on the frozen frames without waiting for generated input 303.

## Earlier 3. Vendored base

The merged lead tree already contains the corrected 006 files. Each mode of check.sh runs the shared refresh tool in verification mode before the join. All four files matched 006 with zero copies. There is no private vendor directory in this group.

## Additional mutations

The full check uses `kmutate FILE.lsrk --root . --run 'python3 oracle/mutant.py' --max 1 --seed 1` for every file in sources.txt. oracle/mutate.sh sets the vector, shell and output paths. The supplemental sweep used `--max 2 --seed 20261215` on all 18 files. I replayed all 36 supplemental Wasm programs against the final committed frames, windows and capacity digest. The result was 35 refusals and one equivalent change. The sweeps can overlap and their totals are reported separately.

| Surviving change during development | How the final checks distinguish it |
|---|---|
| store.lsrk line 70 accepts a colon before a nonterminal token | Component, routes and collection headers with and without a following token. The changed program failed at operation 68. |
| entry.lsrk line 39 validates the text again on every step | An EOF-only property probe puts an invalid sentinel outside every token spelling. The standalone parser rejects the encoding. The trusted step reaches the dispatch refusal without scanning unused bytes. This is a private instrumentation probe. Production hosts still lend valid UTF-8. |
| collections.lsrk line 391 combines two bad ranges with AND | The Wasm probe independently reverses the offsets and advances the split beyond the loan. It also checks both valid endpoints. |
| route_path.lsrk line 40 treats any nonempty segment as a possible typed parameter | Six cases include `/docs:uint` and `/:docs:uint`. The previous mutant failed at call 2012, operation 105. |
| collections.lsrk line 368 changes a flag supplied to query operation 0 | This operation returns the write lookahead before any use of that flag. Only operation 2 consults the flags. |

mutation-survivors.tsv also records the reviewers' four equivalent changes, including A2. A2 swaps two references to the same identifier in an accepted `ended` option. None of those changes counts as a refused mutation.

## Scale results

The table gives one measurement at 4000 items in each workload on Linux x86-64. The work counters count tokens packed, cursor advances across calls including retries, and completed K ABI calls. All 35 comparisons passed. The full five-size series is in evidence.json.

| Workload | Rust ms | Adapted ms | Packed tokens | Cursor advances | Calls |
|---|---:|---:|---:|---:|---:|
| `routes_decl` | 28.890 | 42.060 | 16007 | 57423 | 4009 |
| `sequence` | 18.558 | 30.686 | 16013 | 80066 | 6 |
| `task` | 12.946 | 11.528 | 16015 | 48458 | 4006 |
| `resource` | 4.530 | 7.153 | 8010 | 15161 | 4007 |
| `component` | 12.599 | 25.265 | 20007 | 82583 | 12006 |
| `action_body` | 10.007 | 22.857 | 28005 | 30301 | 8004 |
| `property_decl` | 13.090 | 11.210 | 12007 | 35045 | 4006 |

## Verification

I ran `./check.sh` from a fresh archive of b2bbf7778 with empty Cargo and Laser caches and compared SHA-256 snapshots of all 520 syntax files before and after the check. They agreed. The separate `./check.sh build` with RUST_TREE unset produced byte-identical joined K. The lead join of 105 sources also passed `laser check` in single-file and two-module forms.

The full check passed 2262 three-arm tests, 18 file mutations, 37 targeted changes and 168 unmodified Cargo tests. It matched 4168 distinct harvested inputs, 521 focused sources, 14 direct regressions, three panic pairs, 20 million generated method inputs and one million byte cases. Wasm matched 2256 calls through each entry point, including 711 resumptions, 98 clause windows and 80970 short-loan checks. All 40 bypasses failed as intended. evidence.json records the exact pins, compiler checks, generated counts by method, host and scale series.
