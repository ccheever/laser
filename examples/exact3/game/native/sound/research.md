The unmodified sound and guide tests exercise K through a disposable copy. The ring skip control breaks both ring cases. The device test is ignored by its author and remains so. Held and live simulations, sample equality, the seeded publication gate, callback allocations, retries and stale opens are exercised in Rust. Isolated K vectors include the actual interleave loop extracted from handoff.rs with synthetic planar inputs. Tests for device and output policy inspect private decisions separately.

The adapter retains Rust storage for opaque values and shared atomics. Calls to the Sound, Player, native session, CPAL and Wake APIs remain Rust. No independent reimplementation of those dependencies is included here. The header reader uses gd_take and gd_length from game/data. Its codec and text helpers are unchanged copies from math/vendor/game-data. The eight-frame mono benchmark uses the original Rust loop and one generated ABI call for each loan. The call costs dominate on these tiny blocks. It does not measure a hardware callback.

The sound session now owns the outstanding credit and retry state in K. The adapter supplies a persistent array in place of separate Rust fields. A short-array test now feeds a refusal for the current generation, so skipping validation produces a visible result. Callback and teardown interleavings beyond the supplied tests remain a risk. The sound and audio ports do not replace the required opaque Rust Player and session callbacks in this integration.

The worker marks an open before sampling the generation and clears the mark before deciding whether to publish a stream. K requests the two observations in order. The private test covers cancellation before and after the platform call, failed and retained pauses, stale opens, reopening and close. A real device and thread scheduling remain outside the trace.

## Measurements

One million mono interleaves of eight stereo frames. The table gives medians of seven alternating optimized pairs with matching checksums. See baseline.json for raw samples. Linux process peak RSS includes startup and can reflect the parent high-water mark. It does not isolate heap allocation.

| Arm | Wall time in ms | Peak RSS in KiB |
|---|---:|---:|
| Rust | 7.044 | 18432 |
| K | 35.048 | 18432 |

## Fault injection

The full check runs the fixed edits in oracle/mutations.json. The separate kmutate runs in oracle/sweeps.tsv sampled each implementation file. No sample timed out. Use `kmutate FILE.lsrk --root . --run "python3 oracle/sweep.py FILE.lsrk"` to replay the relevant tests for one file. The sweep selects tests that reach that file and retains their transitive calls. See mutation-survivors.tsv for each equivalent edit.

| Source | Seeded | Refused | Equivalent |
|---|---:|---:|---:|
| handoff.lsrk | 40 | 38 | 2 |
| heard.lsrk | 40 | 40 | 0 |
| ring.lsrk | 26 | 26 | 0 |
| launch.lsrk | 23 | 23 | 0 |
| session.lsrk | 40 | 40 | 0 |
| system.lsrk | 18 | 18 | 0 |
| device.lsrk | 33 | 32 | 1 |
| worker.lsrk | 40 | 40 | 0 |
fifo.lsrk had 40 refusals in 40 attempts. turns.lsrk had 40 refusals in 40 attempts. platform.lsrk had 39 refusals in 40 attempts. block.lsrk had 40 refusals in 40 attempts. publish.lsrk had 40 refusals in 40 attempts. The original mutation observations used Laser 3214567e49a7c269f30b969994aa3e2fde1541a2.

Both arms passed 37 sound tests and 22 guide tests with one device test ignored. Generated comparisons covered 1,000,000 headers, 8,192 queue events and 8,192 mix inputs including signed zeros, infinities, NaNs and a subnormal. Compare by bits except for NaN payloads, which are compared by class. The sweep checks invalid entry contracts separately from the 52 passing K and wasm tests. Successful ABI entries are observed during the integrated run. Missing an entire entry is detectable, although this cannot prove that each call site uses its result.

## Consumer turns

The new check separately compares 1,024 seeded world turns with changing sample rates, losses and deferred opens. Both runs agreed on the callback counters, output format, refusal and reopen counts, ticks and digest. All 32 combinations of the two drains, suspension, lateness and silence flags are exercised. The final run passed 54 K tests per build including wasm32, 59 Rust tests per arm with one ignored, and rejected nine fixed edits.

An earlier stock run failed seeded_three_storage_that_grows_in_a_burst_is_refused with steady [3, 0], burst [17, 0], reopened [29, 0] and ticks 169. The adapter passed. The assertion comparing the two suites stopped that run. Repeating with RUST_TEST_THREADS=1 for both suites passed. This still exercises the concurrent callback and world threads. A single run does not establish the cause of the earlier failure.

## Platform completions

The harness extracts the two start methods and replaces only their CPAL services and callback construction with deterministic doubles. All 8,192 seeded starts matched, including loss notifications, selected sample width, unsupported formats, configuration failures and full error text. A second test starts 256 generations through System with two immediate losses for each. Only one loss reached the reader in each generation in either run. The two generated tests run separately from the original 59 that passed in both arms. One hardware test stayed ignored. The platform update passed 56 tests per K build and rejected ten fixed faults.

## Callback ordering

A suspended fill skips the receive and render phases. A normal fill drains every packet, returns its spent storage, renders with the computed stride, and conditionally publishes the refusal before releasing credit and publishing statistics. The K test exercises each combination of refusal, suppression, previous publication and backlog. Three invalid entries exercise the contracts separately. The original quiet test and its three seeded cases passed in both full suites. The 1,024 world turn traces agreed. There were 57 passing tests in each K build and 11 rejected fixed faults.

## Ring handoff

The full comparison used 8,192 operations at eight capacities including zero, a one-slot ring and non-powers of two. Boxed values exercise moves and failed sends. The oracle also receives during the publication callback. The first sweep allowed a zero write capacity through the entry contract. Adding a separate invalid write probe caught that relaxation. The final sweep rejected all 40 edits. Both original ring cases failed when receive was replaced with the empty response. The finite interleavings tested here do not prove the absence of races. Slot counts beyond the u32 ABI and generic destruction remain outside the claim.

The final run passed 59 tests on each K build, 59 sound and guide tests on each integration arm with one ignored, and rejected 12 fixed edits.
