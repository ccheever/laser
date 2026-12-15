# exact-loader audit response

The independent review found gaps in the checks and in ownership of
diagnostic text. Its wrong results were on seeded mutants. The reference
and original K implementations agreed on the reported inputs. The
four witnesses below are committed K inputs shared by native replay
and the focused wasm checks. In a separate temporary copy for each
fault, oracle/witness.py requires an actual failing K test. A build
error cannot satisfy this check.

## F1. Saturating deadlines

oracle/audit/cache.lsrk stores a cacheable response with max-age
18,446,744,073,709,551,000 ms and stale intervals exactly at
and beyond the remaining u64 range. It includes the reported
1,000,000 ms interval and observes the stored deadline. Replacing
loader_add with ordinary addition fails test_loader_swr_addition.

## F2. Encoded byte cap

oracle/audit/exls.lsrk sends three GET rows through loader_encode.
Three bodies of 21,814 bytes require 65,537 bytes. The cap must take
precedence over the short output buffer. Shortening one body by a
byte must fill the same 65,536-byte buffer exactly. Changing the cap
to 65,537 fails test_loader_encoded_size. The seeded driver compares
the public diagnostic and encoded bytes against Rust as well.

## F3. Closed sessions, mixed queues and the mutation sample

oracle/audit/core.lsrk compares both complete messages for closed and
open sessions. oracle/audit/faults.lsrk distinguishes the first queue
slot from the following slot of another kind. Forcing the open branch
fails test_loader_failure_text. Skipping the first slot fails
test_loader_transfer_mixed_kinds. The default check now replays and
mutates all four witnesses.

The broader sweep uses kmutate seed 1 and up to 64 trials per local
file. This is a sample. The four named mutations run separately every
time, independent of sampling. Use ./check.sh mutate to reproduce the
per-file ledger and compare the identities of all survivors with
mutation-survivors.tsv. Use ./check.sh bounds for the focused suites.

## F4. Provenance and portable builds

oracle/check.py reads K_PIN or its alias LASER_PIN, validates a full
commit, hashes the selected binary and runs rustc --version. There is
no coordinator pin file lookup. For a Rust tree without Git metadata
it uses EXACT3_PIN. oracle/rust.py resolves actual library directories
and exact_loader from Cargo compiler-artifact messages. The committed
Unicode table keeps ./check.sh build independent of the Rust tree.

## F5. Generated differential

oracle/parsers.rs uses seed 1315051169700319489. It checks one million
inputs per entry against the pinned Rust implementation. The private
parsers come verbatim from that tree. It compares URL admission,
same-origin resolution, HTTP cache headers, EXLS encoding and EXLS
decoding, including refusal text. Cases vary control characters,
Unicode whitespace, bracketed hosts, ports, schemes, dot segments,
duplicate directives, malformed lengths, invalid UTF-8, all byte
values, binding checks, and exact limits. Errors include the differing
input. The observed case and acceptance totals are in evidence.json.

## F6. Header rendering

The adapter lends field spans and unquoted UTF-8 to loader_debug_headers.
K builds list punctuation, tuple separators, string quotes, escapes
and lower-case hexadecimal scalar values. EXLS uses the same K string
routine for diagnostic names. The check regenerates the committed
Unicode 18 escape intervals with the pinned Rust toolchain, verifies
every scalar against Rust and compares a million rendered header
lists. The host supplies backing storage. No serde derives or Rust
Debug rendering produce the adapter's answers.

## F7. Test counts and adapter bypasses

Test names come from Cargo output. The check compares the observed
cases, the stock and integrated names, and the per-case trace files.
It compares public probe bytes before counting output lines. It also
runs the ignored dependent probe separately and compares its result
and diagnostic across both builds.

The temporary observer assigns each K callee a thread-local entry
counter and each adapter call site a distinct identity. The normal
call must advance its own counter. On first use the observer injects
an early return of that same answer into the same check. It requires
rejection and records the site. The run must cover the entire
committed site list. This includes both manifest flag getters, the
URL wrapper and retries. Removing a call, changing its target or
returning early leaves a missing or changed site. The original Rust
tests run again after all instrumentation has been removed.

## Mutation results and limits

The sample contains 1,027 mutations across 18 files. There were 1,010
refusals, 17 documented equivalents and no timeouts. Refusals include
build failures for syntactically invalid mutations. The four named
audit witnesses require a runtime failure. The ledger combines
per-file sweeps after adding the boundary cases. The new launch
files added two equivalent mutations. One rejects a truncated string
through a different branch. The other rejects bytecode with no return
one step earlier. The redirect flag in top.lsrk is only inspected
when redirects are present, and the loader supplies none. Both changed
decimal loop hints produced byte-identical focused wasm images.
The table in mutation-survivors.tsv explains each remaining result.

The new coverage includes empty and escaped fields, Unicode trimming,
prefix sorting, duplicate 304 fields, freshness with must-revalidate,
capacity, pruning and retained history, parked tokens, mixed queues,
invalid table shapes, cancellation, dispatch, both guard paths,
resource names, route fragments, plan reset, malformed UTF-8 and the
maximum two-byte flags value. The focused checks include repeated
suites. No vendor dependency was counted as loader source.

## Completion of the two launch paths

The adapter previously called Rust Plan::decode and LaunchSet::derive.
Both calls have been removed from the loader implementation. The plan
group's K decoder publishes owned bytes and row cells. The loader
reads those cells in derive.lsrk and walks expression bytecode in
terms.lsrk. It charges text and nodes, follows both branches, rejects
ineligible requests, inserts missing headers and discards every row on
the ninth admission. query.lsrk checks the read-only restriction.
The carrier converts the K results to LaunchRow fields. The two
operations that parsed resource IDs and static lists in the projection
now use the shared K plan lookups. The stock generator still calls the
original Rust methods to obtain its reference vectors.

The additional seeded comparisons in oracle/plan_inputs.py cover
one million encoded plans and four million launch inputs including
documents, expression trees, guard lists and static page lists.
oracle/boundaries exercises the row, slot, charge and stack limits,
including short prefix and partial quote cases. A short query initially
trapped in the focused wasm suite. K now checks the remaining length
before matching each quote sequence. research.md records the early
failures, including the first observer run that missed loader_escape_code.
A new public header diagnostic executes that path.

The plan group still owns its full LaunchSet interface. The loader
needs only its rows. The local code does not report plan-only visit
statistics or rejection explanations. No plan row is included in
loader coverage. Compiler update 4 added wasm32 Arena support. The
shared K reader now decodes a committed EXPL fixture on wasm32.
oracle/wasm_plan.mjs tests the accepted plan, a truncated prefix, an
undersized output loan, launch derivation and both lookup operations.
oracle/launch_inputs.rs verifies the fixture against Rust.

## R13. Shared code

The text and digest files now match base 006. The plan reader uses the
same text dependency. The check compares the actual files with all
published snapshots when available and verifies the 006 SHA-256 values
even in an export containing just the loader. It prints matches and
records the two hashes. The three active location and route files
that had fallen behind their providers also match 3b5476346.

## Verification on compiler update 4

The clean archive at d1f4b4bfd used 9d7587d8 and Rust 1.100.1.
All three libraries built with Lean on native64 and wasm32. The
standalone export without a Rust tree produced identical joined K.
The 306 K cases passed on all four builds. Both native integrations
passed 89 loader tests and 34 default dependent tests. The extra
ignored wake probe failed identically on both sides. research.md
includes its diagnostic. The observer compared 19,751 events in
89 files and 37 public outputs, reached all 142 tracked K bodies
and rejected bypasses at all 85 adapter sites.

A second complete per-file mutation sample on 9d7587d8 matched the
ledger for every file and survivor. The focused wasm images for
both changed decimal invariants still match the original byte for byte.

The default check rejected all 20 three-arm edits and all four audit
witnesses. It also passed 309 focused wasm invocations, including
repeated suites. The ten generated comparisons covered one million
inputs each. evidence.json records the actual pins, binary hash,
commands, observed counts and the ignored test result.
