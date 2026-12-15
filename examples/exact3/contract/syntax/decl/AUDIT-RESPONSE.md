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
