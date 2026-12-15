# Session verifier audit response

The review covered the verifier at 7ed7c602a on compiler 91ed8193.
This rerun uses compiler 335a4d450 and the same Exact3 pin fa6a2bcc.
The ledger excludes the separate API crate. The audit reported a wrong
answer with a seeded change to the walk. It found no wrong answer on
the unmodified implementation.

## F1. Multiple scroll targets

The new walk tests check consecutive indices with two preceding
presses and with no presses. The clean focused build passed all 21
tests. With the audit's reversed subtraction, 19 passed and both new
ones failed. The check also rebuilds the reversed version for Wasm
and requires a replay failure.

The Rust oracle now uses apps/apple-gestures/app.contract as well as
the prior route fixture. Both exact-state walks, at budget/depth 64/3
and 256/4, observed three scrolls and six states. The test compares
paths, scrolls, keys, actions, writes, parents and result counters
with elapsed time excluded. The bounded route cases retain the
matching Rust and K duplicate-root panics, including budget zero.

## F2. Discarding a successful K result

All 115 per-entry bypass tests detected the missing K operation. Extra test bindings
flip one bit of the returned projection or digest after a successful
native call. The honest adapter must forward the exact changed pair
and fail the ordinary comparison in each case. A separate binary
deliberately calls K and then returns the stock Rust projection.
It must pass ordinary vectors and fail both forwarding challenges.
This control targets the two outputs implicated by the audit.
The other entry controls check bypasses only.

## F3. Remainder

Properties now calls base_fmod from the shared libm remainder source.
All 20 vendored base sources are identical in snapshots 006 and 007.
The final sync added 007. The base refresh reported 20 matches and
zero copies. The Rust control
uses libm 0.2.16 and native %. All 1,000,400 bit pairs agreed, counting
NaNs by class and distinguishing signed zeros. The direct K tests
also cover subnormal operands and special values.

## F4. Fresh mutation evidence

The check stages the K implementation, its dependency prefix, tests
and assertions from the committed vectors for each mutation group.
kmutate uses seed 1 with 40 samples per file and up to 44 for canonical.
Every clean copy must run first. Each fault is rebuilt in its own
copy. The runner records compiler diagnostics separately from failed
Wasm tests and rejects infrastructure errors and timeouts. The check
runs the forced digest and reversed scroll mutations separately.

Newly observed survivors led to tests for a full 64-byte page exceeding
the remaining length, an empty final index window and a second line
inside an excluded test module. The last vector also runs in the
one-shot scanner. The audit's equivalent visibility-prefix edit m4 is
in mutation-survivors.tsv. A direct signed-limit test now distinguishes
the checked brace increment in m8 from the release wrapping increment.
All 29 unchanged groups ran. Of 1,164 mutations, replay refused
1,143 and the compiler refused 21. No mutation survived or timed
out. The TSVs in oracle record this run. They are outputs only. The
survey is a sample, with no claim to exhaustive mutation coverage.

## F5. Host comparison

The check now runs the macos_ filter on the pinned Rust table suite
and compares each test name and outcome with the dependent suite
through the K adapter. Stock Rust passed all nine on macOS 27.2.1,
including the three additional failures in the audit. The audit's
macOS 27.0.1 host was unavailable for a paired run. A difference
between host reports does not establish its cause.

## F6. ABI lengths

The adapter checks projection capacity before narrowing. Above the
ABI limit K writes the tag, copies key pages and carries SHA-256 state
between windows. All 130 Rust cases also use 64-byte windows. A
separate test streams 4,294,967,303 bytes through K and Rust sha2
with 1 MiB of repeated input. Both produced
5f0aaf6ad2fb3ec1def160060bd0317b313eae6937bc743ca234a934da2604e9.
This exercises actual hashing across the boundary. It does not
allocate a contiguous multi-gigabyte CanonicalCore.

The index now compares complete lengths and pages of bytes with one
collision or merge per row. Both forms agree with Rust over 4,096
operations. The streaming scanner carries u64 offsets and line numbers
and runs on the same million inputs as the one-shot scanner, using
seven-byte windows. Directory ordering can merge runs without packing
all paths into one slice. Ticket history has spill rows, and pending
work can use separate windows for the four fields. Tests force small
windows and explicitly exercise offsets around 2^32.

The ABI still represents a single slice length in u32. The index
retains u32 row links and the ordinary table doubles on growth. The
check does not establish support for billions of distinct rows, one
multi-gigabyte diagnostic or arbitrary oversized strings passed to
other single-loan engine and dependency interfaces. No Rust algorithm
takes over on the new paged paths.

## Checks beyond the original verdict

The regular verifier reported 114 passes, six failures and 16 ignored.
All six failures match the stock controls. The K-backed CLI passed 166
and failed the same compatibility wording fixture as Rust. All nine
stock macOS outcomes matched. The separate debug invocation passed the
11 ignored cases. Six further diagnostics ran in their own test target.

* The bounded Notes verifier returned held, held and unknown. The
  save and explicit-clear probes used the actual action delimiter and
  boolean operators in the pinned app. Both reproduced the intended
  false claims and input sequences.
* The Notes engine guard checks ran all three controls and three
  edited variants using the current boolean syntax.
* The property visitor attempted all 23 original strings. Property
  numbers 2, 3, 12, 15, 16, 18 and 23 failed to parse. The extra loop
  with current operators reported five checked, three exhaustive and
  15 unknown.

The guard and property loops exercise dependencies directly. The new
target stays separate from the pinned Rust suites. CLI, id_and_enum
and footprints_and_certify remain at rung 0 because the original edits
or full loop could not run.

The release rerun passed all four readings. The unchanged release
case failed at line 56 on node 28 versus 26, as it did on stock Rust.
The separate url_after_seeded_walk target restarts the same fixture,
uses the restored panic seed and depth two, waits for the receipt
and requests the URL. It verified a false runtime claim, the router
refusal text and a successful URL response. All inputs in release.rs
therefore ran through the integrated build. Its row is replayed at
rung 2. The failing assertion still blocks rung 3.

The first supplemental target reached the URL call, then failed on
removal of a directory the session had already deleted. The probe
now tolerates only NotFound during directory cleanup. I reran the
release profile with oracle/hourly.py. The pinned suite result was
identical, the supplemental probe passed and the profile exited 101.
The release entries in [evidence](evidence.json) and the [release
record](oracle/hourly-release.json) come from that rerun. Both the
joined source and native archive hashes match the full check.

The final K-only replay ran outside the checkout with the Rust tree
and both pin variables unset. All 1,010 cases passed on the three
laser test arms. The regular run also passed those cases on Wasm.
No status here grants adoption or coordinator review credit.
