# Grants port observations

## What the results establish

The K library has 4,321 local source lines in 23 modules plus 229
lines of vendored base text helpers. It handles all the
recorded inputs from 56 original unit tests, 155 fixture specifications
and 158 fixture requests. The sweep also includes boundary values,
missing graph references, simultaneous policy changes,
JSON scalar boundaries and deterministic inputs from seed 3650401. The 4,404
observations include nested calls within individual tests.
The collector builds a scratch copy with hooks at function entry and at
the filesystem callback. It links the original crate separately for
answers and checks that the new JSONL matches the committed file byte for
byte. There are 24 root tests, 10 policy tests, seven quoted tests, five
subsumption tests, three each for local, presence and process, and one
for SHA-256.

The generated 164 batches return the first mismatching one-based vector
index. The 37 private K tests cover loan bounds, internal cursors, retry,
stream splits, graph operations, browser sequencing and refusal.
Lean approved 2,136 of the 3,736 sites in the native production module.
The remaining 1,600 retain runtime checks. The verification
does not cover functional postconditions. [Evidence](evidence.json) records each
rung, both pins, source and vector hashes, tag counts, Wasm results and
the first failing event for each line of [mutations](oracle/mutations.tsv).
A compile failure, trap without a vector mismatch or surviving change
cannot pass the mutation runner.

The extra release-mode comparison uses seed 0x36451 and tests 4,096
service types, 4,096 addresses in both loopback modes plus metadata,
1,025 SHA lengths and encodings, 2,048 path spellings, 512 ten-line
process specifications, 2,048 presence sequences and twelve origins.
The native gate also tests every scalar at the start and in the middle
of a label, rejects surrogate byte spellings, and compares 1,136,367
additional labels and 7,524 generated JSON documents. See the
[audit response](AUDIT-RESPONSE.md) for the input construction. These
sweeps are separate from the three-arm replay.

The integration workspace runs all 56 original unit tests, two private
adapter tests, two public boundary tests and, on this Mac, 80 unit tests
and three seeded tests of exact-secrets. It bypasses the Rust policy
engine, parser and URL implementation. It also compares every field of 445
policy parse results, 127 public API outputs and the results of passing
869 inputs from url 2.5.9's URL test data to both versions of origin_of.
We ignore the URL suite's base field because the grants API takes one
string. These comparisons use the executable Rust crate for expected
answers. The two test files retain their original contents.

The coverage table counts line feeds with `wc -l`. Its nine production
files contain 4,469 lines and its two replayed test files contain 720,
for a total of 5,189. The assignment counted one additional empty line
per file. Neither the adapter nor the test harness earns source credit.

## Ownership and costs

K owns typed row ordering, insertion, duplicate elimination, host and path
checks, policy JSON decoding, error aggregation, graph traversal, budget
comparison, canonical labels, policy identities, deploy approval, diffs
and OTA decisions. Nothing in the K library calls Rust or a host parser.
The caller owns physical capacity. K allocates by advancing offsets and
publishes after success. A new root appends to the same storage, allowing
comparison with a previous root. The two breadth-first graph walks reuse
a link slot with separate visited bits. Missing nodes remain visible
during error collection and cannot enter a successful policy.

A grant occupies eight u32 words plus its text and operation payload.
A JSON node occupies twelve words plus decoded text. The output doubles
as the path stack. The SHA state occupies 104 bytes. Parsed presence
fits one u32. Public constructors can also supply a sequence of raw words.
Ordered linked object keys and insertion-sorted grants can take
quadratic time. Indexed process queries rescan the input. The policy
hash uses a caller-sized label buffer. A fixed 4,096-byte staging limit
on policy labels was removed, and OTA refusals now write directly to
the caller's output.

Local helpers cover UTF-8, Rust whitespace, strict IP addresses,
Windows names and UTF-16 length, URL authority parsing, RFC 3492
encoding and delta checks, JSON strings, integer budgets, ordered maps,
sets and SHA-256. No other workspace dependency was ported. The unchanged
base 006 text snapshot supplies byte comparison, ASCII conversion,
UTF-8 validation and scalar decoding. Local digest and JSON implementations
provide streaming SHA-256 and the parser-specific diagnostic positions.
Compiler update 1 allows shared integer record declarations, but functions exchanging gr_Grant, gr_Doc,
gr_Words and gr_Origin still need a joined module. All four records
are private in types.lsrk.

## Limitations and counterexamples

The executable reference disagrees with the fixture's acceptance flag
on eight specifications. The collector prints each discrepancy and
keeps the Rust answer. The fixture file is unchanged.

```text
fixture differs: "net.fetch https://example.com/path?q#f"
fixture differs: "net.fetch https://a..example.com"
fixture differs: "net.fetch app://host:1"
fixture differs: "net.fetch https://*.a..example.com"
fixture differs: "net.fetch HTTPS://API.Example.COM:443/path"
fixture differs: "net.fetch app://one:1"
fixture differs: "net.fetch custom://*.127.0.0.1:90"
fixture differs: "net.fetch custom://EXAMPLE.com:90"
```

The following disagreements were found during development and are now
covered by regression inputs. The host with a decomposed accent became
`xn--example-tge.com` before NFC composition was implemented. Rust
returns `xn--xample-9ua.com`. For `{"version":1.7976931348623158e308}`
the first scanner reported an integer-version error and Rust reported
`number out of range at line 1 column 33`. With a 17-digit exponent of
nines K initially reported column 30 instead of 23. All three now agree.

A second probe found 14 URL differences. For instance, K accepted
`file://host:8080/path` while Rust returned `invalid international domain
name`. K also returned a port error before a malformed host error. File
authorities now handle drives, localhost, forbidden credentials and
ports. Opaque hosts get the empty-label check. URL syntax errors precede
port errors and grants-specific checks follow them. A long escaped ASCII
label bypasses the temporary Unicode scalar array. The probe now passes
and 46 additional authority cases are in the replay.

The checks exercise the public grants interface. General-purpose URL
behavior and an exhaustive enumeration of Unicode sequences lie outside
this study. A malformed browser completion is tested in K. The real
browser executor, actual filesystem resolution and an application VM
are outside this harness. The memory baseline is for one digest workload.

## Development failures and recovery

* Default SDK linking reported `ld64.lld: unknown target arm64e.x1-macos`.
  Use the installed 26.5 SDK. Apple ar rejected `rcsD`, so clang compiles
  the emitted C with contraction disabled. Standalone rustc gave E0514,
  then E0463. The locked Cargo harness now selects the checkout toolchain.
* The initial verifier reported `LEAN CERTIFY_FAILED (552/914 sites)`.
  Bounded digit loops and immutable endpoints fixed the cutpoints.
  Moving row subslices outside loops also resolved LEAN_CUTPOINT_FAIL
  in gr_hash_extras and gr_diff_grants. Arena.as_slice gave LSR0107 and
  FixedArray of records gave LSR0102. Offset tables and explicit loans
  replace those constructs. The lane blocker log contains reductions.
* The early replay reported 108/109 batches and event 1494 on all arms.
  FsRead and FetchMethods shared a sort rank. Fixing the offset restored
  label order. A zero-run mutation survived local address classification
  until we added direct comparisons of canonical IPv6 spellings.
* Wasm linking reported `undefined symbol: __multi3` on checked u64
  multiplication. Bounded shifts and additions replaced the variable
  radices. A later build reported `RuntimeError: memory access out of
  bounds` on the permit batches. Smaller replay-only scratch buffers
  restored all cases. A 70,000-byte local reproduces the runtime failure.
* The first request-URL change produced `118/120 passed`. All three arms
  reported events 179 and 2868 for the malformed grant targets `:` and
  `1http:`. Checking the authority delimiter first for grant lines
  restored the original errors.
* A leading zero in `00` and a malformed four-digit Unicode escape gave
  the wrong diagnostic or column. The new scanner stops at the end of
  a scalar and lets its enclosing container diagnose trailing bytes.
  String parsing now consumes a complete hex quad before reporting
  an invalid digit. The two probes now agree at columns 13 and 26.
  They are included among 22 additional JSON observations.

## Paired SHA-256 baseline

At the earlier dc92ac9b compiler pin, one `./check.sh bench` invocation
ran `sha256_4096x4096` on the shared
arm64 Mac. Each sample hashes the same 4,096-byte buffer 4,096 times per
arm (16 MiB each), optimized Rust first and then the native K binding.
The driver checks the digest before timing and after each pair.

| Sample | Rust ns | K ns |
|---:|---:|---:|
| 0 | 50,483,875 | 76,092,500 |
| 1 | 46,405,750 | 78,287,667 |
| 2 | 50,751,000 | 78,094,166 |
| 3 | 50,132,375 | 79,957,000 |
| 4 | 48,902,625 | 77,170,458 |

The median was 50.13 ms for Rust and 78.09 ms for K, or 1.56 times
the Rust duration including the binding. The combined process reached
2,195,456 bytes maximum resident set size and 1,425,816 bytes peak
memory footprint under `/usr/bin/time -l`. These process measurements
cannot attribute memory to either implementation. Timing covers only
one digest workload and includes interference from other host activity.

## Parser integration follow-up

K now retains the integer significand and decimal scale used by pinned
serde_json 1.0.157. Twenty integer cutoffs express the binary64 overflow
decision for decimal powers 289 through 308. The Rust sweep searches for
each transition independently and tests both adjacent values. Longer
exponents report the first i32 overflow. The two numeric counterexamples
above now match. The staged policy_parse.rs reads a K document, including
grant rows, presence, entitlements and package limits. The integration
check compares the entire typed result or error for every policy vector.
Origin parsing reuses the root module’s K authority parser.

The first unsupported-method mutation bypassed the guard, trapping with
`integer overflow: -1 outside Scalar(U32)`. The initial evidence run
refused publication with `assert len(refused) == len(mutants)`. Changing
the mutation to reject GET produced a nonzero mismatch on all three arms.
The original trap remains in the lane log. The unmutated code passed.

## Host normalization follow-up

At the time of the first audit the joined module used snapshot 002 for
validation, byte comparison, scalar decoding and ASCII case conversion.
The base JSON reader lacks serde_json error positions and the digest
module lacks incremental SHA-256. Both needs remain local.

The pinned ICU4X 2.4.0 and idna_adapter 1.2.2 data are committed as
`ucd.lsrk`. The offline extractor in `oracle/unicode.inc` enumerates
Unicode scalars, combining classes, canonical pairs and contextual flags.
It never calls a grants API. The full check compares its output byte for byte with the committed K data. K
performs lookup, canonical ordering, composition, joiner and bidi checks,
and Punycode decoding and encoding. The previously divergent decomposed
accent and its invalid pre-encoded spelling now match. The new host
tests cover opaque schemes, Hangul, Arabic, Greek, input trimming and
forbidden decoded bytes. The 4,112-byte escaped-host probe initially gave
`invalid international domain name` because decoding used a 4 KiB
temporary. Caller loans now hold decoded and normalized bytes, and two
large inputs run in the native sweep.

Typed native operations now carry eight hex digits of length before
each UTF-8 word under tag 256. This keeps even an empty word distinct
from an empty set. Validated JSON still uses compact comma-separated
words, since that schema excludes commas.

## Policy integration follow-up

The second entry point, `gr_typed`, accepts grant rows and a metadata
document. It preserves the independent presence map, arbitrary platform
words, package boundaries, arbitrary versions and typed entitlements.
The document is an adapter transport. K decides which values are legal
at resolution and owns the graph, both hashes and all policy decisions.
The staged Rust policy file retains the public shapes, constants and
original test module. It reconstitutes borrowed return values by node ID
and groups K output by category. Its first call converts to a K tape,
and subsequent queries rebuild the view. That conversion costs memory
and time outside the SHA baseline.

Fields and records now use bytes FE and FF, which cannot occur in UTF-8.
Initially the separate projection test also emitted FF instead of the
reference newline. Event 2333 failed. Restoring the projection's newline
left the new framing confined to the policy protocols. An intermediate replay
build diagnosed LSR0010 for mixed precedence. Parenthesizing the
expression fixed it. A second runtime comparison covers
all 32 combinations of nonempty diff categories, 80 single-field budget
pairs and four constructed public policy transitions with empty names,
NUL bytes, tabs, newlines, commas and non-ASCII text.


## Workaround audit and the root interface

The static audit strips literals and comments before checking names and
calls in the joined program, generated tests and reduced mutants. It found no nonliteral
eq_at, unresolved calls, duplicate names, f32 arithmetic, Slice[i64] or
arena use. The largest sum of explicit local arrays per function in
the final replay is 21,732 bytes. This estimate excludes nested frames.
The Wasm link now reserves 1 MiB and every replay runs under Node.

The integrated GrantSet keeps a vector of owned Rust values. K selects
the slot, rejects duplicates and compares method sets, operation strings
and unknown schemes by value. The root adapter removes the old native
and Wasm URL bodies. The request, size and completion API retains only
four words of state between calls. Fifty successful origins supply
the two-call executor protocol with NUL-separated replies. Private
checks exercise invalid UTF-8, negative or zero sizes, short copies,
repeated completion, invalid ports and DNS labels.

An early URL test literal failed to compile with `unknown character
escape: y`. A raw string preserves its backslash. A scratch integration
probe overlapped regeneration of its own inputs and printed
`0 typed policy results matched`. That run earned no credit. The typed
example now rejects empty files and evidence requires one result per
policy vector. Isolated runs matched all 398 results.

## Compiler update and additional checks

Compiler 378c10b8 replaced dc92ac9b during a verification run. It
diagnosed previously unchecked calls in reduced mutation files. The
full joined K program was unaffected. For example, the reduction for
seed 60 retained a function because a constant followed it, but had
removed its callees. The diagnostic was

```text
[LSR0102] unknown K function `gr_sha_init`
[LSR0102] unknown K function `gr_sha_update`
[LSR0102] unknown K function `gr_sha_final`
```

That run failed with `mutations not rejected by assertions` for seeds
57–74 and 77–89. A separate scratch run hit the same error and was
stopped. Neither run counts. The reducer now retains constants separately,
follows calls from the selected tests and audits the resulting module.
A counted refusal requires the same nonzero event number on all three
arms. Each seed uses its own file and log, with at most two test jobs.

Public Presence fields can contain empty words, duplicate keys, arbitrary
text or more than four names. Packing them as validated platform codes
lost information and could shift beyond a word. The new K projection
renders raw words and checks membership in a single traversal. The
120 additional reference comparisons include nine-word lists, repeated
words, NUL, non-ASCII and empty strings. Four additional public API
observations compare rendering and membership through the adapter.

## Clean checkout and failure audit

A clean `git archive` on macOS arm64 ran without SDKROOT. Hashes of every
file in the archived grants directory matched before and after the gate.
With RUST_TREE, LANE_ROOT and KPORT unset and another target directory,
`./check.sh build` produced the identical joined K source. The host-specific
SDK query is conditional on Darwin. The build uses a C object and offline
Cargo on both hosts. The independent second audit reproduced the first repair on Linux
x86-64 except for the unavailable Wasm linker. It observed 77 unit
and three seeded exact-secrets tests on both implementations.

The generated bindings check slice lengths. The adapter checks the
remaining count conversions and table offsets. A public WindowsPath may
contain an arbitrary drive byte, embedded slashes and empty parts. Reusing
the validated spelling dropped information, and truncating after a
refused prefix could silently return the full string. K now receives the
original parts and wide count. The two adapter boundary tests run against
both implementations, including prefix panics above the u32 limit and
names constructed without the process parser. The replay includes 21
prefix and 36 explicit target observations. Multiple invalid fields test
which error wins, including malformed or oversized drive components,
process arity and target errors, and policy root, grant and package errors.

The long ASCII label branch used right-to-left flags while scanning a
left-to-right label. A new Rust comparison failed at `test_gr_origin_3`,
event 1295 in that run. Rust accepts 1,001 ASCII letters followed by a
dot and Hebrew alef. K refused the host. The branch now checks the same
left-to-right properties as the ordinary path. The committed vectors
cover 999, 1,000 and 1,001 characters, valid and invalid initial bytes,
plus contextual joining. Curated seed 95 restores the previous flags.

Two new probes initially failed Lean. The diagnostic for the prefix
loop was `function 58 failed Lean cutpoint check`. Binding the checked
count to a local before iterating resolved it. The Wasm gate later
reported `2747/4476 sites Lean-certified` and failed on function 424.
Separating the OTA capacity loop from the policy test retained all 40
loan sizes and passed. A draft raw-word test also produced `LSR1003`
when it retained a shared view across an exclusive call. Shortening
that borrow resolved the error. The replay at that revision covered all 243
library functions according to the separate emitted-C entry trace
in `oracle/trace.py`. Entry coverage says nothing about untaken branches.

## File-by-file mutation audit

The first `kmutate` pass used seed 1 and a maximum of 40 per file.
All 24 unchanged copies passed. Types and the generated UCD table
offered zero faults. Of 880 seeded changes, the checked Pilot command
refused 678, accepted 201 and timed out on one reversed digest loop.
The command joins each copy, repacks the committed Rust observations
and evaluates K. A nonzero command exit may include a compiler error or
a trap. Only the separate 96 curated checks require a matching nonzero
Rust event across all three native arms.

The first follow-up replay used all 181 tests at `07c2cb90e` on the
original 201 survivors and the timeout. For each changed source the
same shuffled fault positions were reconstructed and checked against
the recorded edit. The replay ran new probes first. It observed 158
assertion mismatches and 24 checked traps, including fuel exhaustion
on the reversed loop, leaving 20 changes to inspect. Five terminal
cursor increments could overflow at the maximum byte index. K now
shares one separator step. The new boundary test rejects both an
unconditional increment and an inclusive comparison, and also checks
the maximum representable drive-component count.

The five changed modules went through a further 200 `kmutate` trials.
The repeated runs refused 178 and accepted 22, including edits seen
before. Replaying those 22 against all 185 tests found 18 assertion
mismatches and one checked overflow. The three equivalent changes
include one already recorded for Unicode. The combined list has 16
distinct equivalent changes. [Run totals](oracle/mutation-runs.tsv),
[per-edit results](oracle/mutation-replay.tsv) and the
[equivalence arguments](mutation-survivors.tsv) distinguish these
rounds. A row's line and column refer to its seed revision. The second
pass overlaps the first and is not 200 independent new faults.

## Independent audit corrections

The [response](AUDIT-RESPONSE.md) relates F1–F9 to individual checks.
The earlier claim that the host and parser results agreed was limited
to the earlier inputs. The newly reported cases reproduced on the Mac.
The reference collector also exposed a custom-scheme diagnostic that
included stripped characters in K. The scheme shown in a no-default-port
error now undergoes the same trimming and tab removal as the parsed URL.

The first repaired URL build reported `function 118 failed Lean cutpoint
check` and the same error for callers 120 and 163. Binding an immutable
authority end and isolating the scheme and port loops restored the Lean
build. An earlier Pilot check also caught two storage regressions when
ordinary ASCII hosts started requiring scratch space. Keeping the direct
ASCII path restored the zero-scratch checks without relaxing them.

Full-table comparison uses the same Cargo.lock as the unmodified
reference. The extractor enumerates range keys, expansion payloads,
canonical pairs, combining class, mark, virama, joining, direction and
post-decode validity flags. Hangul composition is algorithmic in K.
For the runtime check each non-ASCII scalar also becomes a Punycode
payload without first applying IDNA. This exposed the U+FFFD exception
because mapping the replacement character to itself is still a refusal.
The long-label checks cover both sides of the 1,000-scalar encoding
limit and the 2,000-byte decoding limit. The encoding limit applies
after mapping and only when the result requires Punycode.

The audit mutation at the second comparison in the Punycode bounds
check warrants a longer equivalence argument. Let W be the current
weight and I the old index. A digit equal to floor((2^32−1−I)/W)
gives a new index strictly above 2^32−1−W. For W at most 35^6 the
index exceeds 2.45 billion. Even dividing by the maximum 2,000
decoded points exceeds U+10FFFF. A continuation can only increase
the index within the checked range. A larger W would require at least
seven factors. The threshold advances by 36 each round and is clamped
to [1,26], so the factors are a run of 35s, at most one intermediate
factor and then 10s. A seventh factor after six 35s would overflow.
Otherwise the last factor must be 10 and its preceding continuation
digit must be at least 26. That digit alone contributes 26W/10 or
more, above u32::MAX for W greater than 35^6. This proves the inclusive
guard has the same refusal outcome.

### Mutation reruns after the independent audit

At `e86a7aec9`, `kmutate` ran on all 24 implementation files with seed
1 and the default limit of 40 faults per file. The two declaration and
data files had zero eligible edits. Each unchanged copy passed. Of 880
edits, 840 failed and 40 survived. The later changes to Unicode, origin
and grant parsing were tested again at `3d820ce97`. Of 120 trials, 110
failed, nine survived and one timed out. The second sweep can sample the
same edit again. The URL change at `a9265c711` prompted a third run
on `origin.lsrk`. It refused 35 of 40 edits. Together the runs refused
985 of 1,040 trials on the first attempt, counting overlaps.
These counts are separate from the 105 curated mutations
in the full gate.

We carried the exact operators at the recorded line and column forward
to their matching sites. The replay at `91781642c` adds checks for
Hangul endpoints, blocked NFC composition, empty and transparent joining
contexts, invalid host bytes, IPv4 numeric limits, invalid request fields,
short loans, duplicate grant storage, cycles in the dependency closure
and one-sided presence maps. Of the first 50 edits that survived or timed out,
24 now return a failing test number and five cause checked overflow or
bounds traps. The timeout removed the only step past a dot. A focused
Pilot rerun of `gr_normalize_host` on `a.` with a budget of 60,000 passed
on the original and reported `Trap(FuelExhausted)` on that edit. The
remaining 20 have equivalence arguments in [mutation-survivors.tsv](mutation-survivors.tsv),
which also retains the older arguments. [The run table](oracle/mutation-runs.tsv)
and [outcomes](oracle/mutation-replay.tsv) identify the revisions.

The first repository budget check reported `oracle/harvest.rs is 1510
lines, over the cap of 1500`. Moving the new inputs into
`oracle/audit_cases.rs` at `0f1cb0ef4` preserved all 4,369 events
and the complete typed JSONL file byte for byte.

The first clean run after the audit matched all 127 public policy
outputs, then stopped at `origins.rust ... origins.k differ: char 15579,
line 374`. Rust reports `empty host` for `sc://@/`, while the port
returned `origin has no host` as it did for `sc://@`. Seven new URL
inputs, each tested as a URL and a grant, brought replay to 4,383 events.
Before the fix, 196 of 197 tests passed. Event 1396 caught the difference.
The corrected code distinguishes EOF, a delimiter after `@` and a
delimiter after `:@`. Mutation 105 removes the distinction.

At `e067b82f7`, the five edits from the third mutation run all failed
in `test_gr_audit_bounds`. It checks `0x`, `0xAf`, an empty opaque host
after whitespace removal, and 2,000 and 2,001 bytes of Punycode.
Across all three runs, 29 edits now fail assertions and six trap,
including the focused fuel test. The other 20 have the arguments above.

The separate `kmutate` probe was built before compiler Update 3.
Rebuilding it from `2f0700f0c` and replaying all 55 edits on the final
tests confirmed the outcomes, with the same focused limit for the dot
loop. Comparing raw test numbers initially failed on three entries.
The 14 new URL observations moved resolve events 1483 and 1492 to
1497 and 1506, and binding event 1490 to 1504. Each pair of vectors
matched byte for byte. The outcome table keeps the original numbers
for the test revisions named in the table.

The full gate used a clean archive of `a9265c711`. The additional private
assertions ran from a separate archive of `e067b82f7`. All 197 tests
passed on all four arms. A separate emitted-C trace reached all 251
library functions. The final Wasm test build certified 2,971 of 4,746
sites, up from 2,960 of 4,731 before the additional assertions.
The library, event IDs and all 105 reduced mutation programs matched
byte for byte between the archives. Regenerating evidence with the
final replay and Wasm logs changed only the Wasm site counts. The
standalone build also compiled from a fresh cache with the Rust tree
unset and produced the identical joined source. No live browser
executor or Linux host was used.

## Second audit and evidence checks

The second reviewer found no additional behavioral discrepancies. The
[response](AUDIT-RESPONSE.md#second-audit) identifies three missing
checks and their replay inputs. The 21 observations added at `8fd1cf9db`
follow the first audit cases so that seeds 97–100 retain their event
numbers. Seeds 106–108 remove DNS dot normalization, ignore the absence
of a package and change the first allowed biometry policy. They fail
on the same Rust vector on all three native execution paths.

The first run of the test-only binding probe reported `Missing skip
failure` on five entries. No unit test called `gr_method_word`,
`gr_namespace_error`, `gr_presence_push`, `gr_row_text` or
`gr_valid_name` directly through the bridge. A second internal adapter
test exercises those paths, all four presence policies and the budget
lookup paths. All 61 distinct K entry points referenced by the staged
modules are now checked one at a time. The negative run must report
the name of the skipped entry and `Fail(911)`. The unchanged executable
must succeed. The separate nine-source comparison rejects an unmodified
Rust fallback even if the resulting answers would be identical.

The vendored file was absent from the coordinator's stale-copy list.
Comparison with the published files showed it matched 001 and 002.
The replacement matches 005 and 006 byte for byte. The first fault sweep
on 006 refused 39 of 40 changes. Three separators with three output
slots reached the final guard only. Four separators force exhaustion
in the loop. With this extra assertion `kmutate` refused all 40 changes.
The historical 002 rows in the mutation tables describe earlier commits.

The final file sweep used the Update 3 Pilot interpreter, seed 1 and
a limit of 40 edits per file. The vendored file at `1ea508214` and
the 23 local modules at `677fd3e50` accounted for 880 edits. There
were no eligible edits in `types.lsrk` or `ucd.lsrk`. Tests refused
866 edits, including the stalled Unicode cursor that exhausted Pilot
fuel. None timed out. Each of the 14 survivors has an individual
[equivalence argument](mutation-survivors.tsv). I rebuilt the interpreter
from Update 4 and replayed the unchanged suite and those 14 edits
separately. Each run passed all 201 tests. The emitted-C entry trace
on Update 4 reached all 261 functions. These checks supplement the
108 curated three-arm comparisons.

The grammar comparison uses seed 981474742 and runs both builds of a
single Rust example. For each generated input it compares the full
debug rendering of the two results, including errors. It checks origins,
network predicates, names and methods, path components and Windows
errors, presence and process words, grant lines and typed JSON policies.
The generator combines labels and prefixes, separators and embedded
controls, escaped strings, invalid syntax and numbers near the budget
limits. It includes JSON nesting around the serde_json Value limit.
Inputs can repeat. A separate byte sweep compares the valid prefix
length and invalid-sequence length with `str::from_utf8`, plus the
SHA-256 of the same bytes. Byte strings outside Rust's UTF-8 string
domain are kept out of the text-only APIs.

### Compiler identity and residual checks

The first full run after the second audit began under `2f0700f0c`. The machine replaced
the binary while the checks were running. Its final hash comparison
returned 1 after the six generated streams had matched. It wrote no
evidence. The replacement compiler, `9d7587d8f`, is included in the
merge at `3b5476346`. I restarted the full check from a fresh archive
with the same K and harness sources.

On byte-identical production K, Lean approved 2,136 of 3,736 sites,
down from 2,138. Counting residuals by function and source line locates
both additional checks at `resolve.lsrk:192`. The importer lookup returns
the reserved zero node or an index into a twelve-word record. The update
to `j[importer+10]` now retains overflow and bounds checks on both uses
of the index. Twelve other site numbers changed within their respective
lines without changing those lines' residual counts. The Wasm replay
retains the same two additional checks in aggregate, with 3,040 of
4,833 sites approved. Functional postconditions remain outside this
verification.
