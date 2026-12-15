# OAuth port study

## Identity

The first slice compares 35 Rust answers including the test collision pair,
UTF-8, NUL, empty strings, SHA padding transitions and lengths crossing a byte.
Two private tests cover malformed UTF-8 and short output. A mutation removing
the length prefixes fails all 35 oracle checks. Lean leaves runtime checks
(see evidence.json). The framing loop streams into 64-byte blocks with u64
positions and no heap or pre-concatenation. Base 005 supplies SHA compression,
hex and UTF-8 unchanged. The borrowed array follows the explicit write and
publication convention in LLP 0037. No change to the compiler is proposed.

## Diagnostics and transport

The error visitor reads every unknown value as JSON, while the token
visitor skips unknown fields as serde IgnoredAny. Both preserve duplicate
names until the schema can judge them. The K visitor accepts positional
token records and validates the bearer and identity before publication.
The initial replay compared acceptance, lifetime, refusal, retryability,
display text and code. It did not compare all decoded fields or I/O.
Base 005 supplies the cursor, string decoding and decimal conversion.
The check joins unchanged vendor files, normalizing indentation and
removing sibling imports. The name check uses secrets/lib and its grants
text dependency verbatim.

The first account_key benchmark in oracle/baseline.csv includes both
implementations in the same optimized process. K was slower on all
eight pairs. Peak RSS covers both, without a separate heap comparison.
There is no independent noise control or adoption claim.

## Endpoints and field checks

129 additional comparisons cover the URL lists in tests/session.rs, name
boundaries, controls, encoded duplicate and reserved query fields, port
ranges and callback schemes. The IPv6 reader comes from grants/local.
The local URL subset has no complete IDNA or WHATWG host normalization.
Acceptance outside these cases remains a risk, especially malformed domains.

## Durable records

The reader respects unknown-field rejection and distinguishes null,
absent, legacy integer and precise deadlines. Using the Rust lease API,
21 vectors compare committed revision or refusal. Accepted canonical
inputs must serialize byte-for-byte, including omitted zero turn and
the original deadline type. The 264 checks include short and malformed
input, but do not exhaust serde untagged representations.

## Request loop

The same named tests passed on the original five-package closure and on
the K overlay. The check removes all six production bodies and verifies
the installed sources. It also replaces the step call with an early exit
and requires a test assertion to fail. The first run left helper examples
in the workspace (E0601, missing main in errors.rs). After removing those,
71 cases across both packages failed. The first failure was IssuerMismatch.
The JSON visitor stores subject before issuer while the frame named them
in reverse order. The fix corrected the frame offsets. The unmodified
suites then passed. A status-only token vector could not catch that swap.

The frame borrows disjoint words, bytes and scratch. One resume point
selects each effect. A failed durability confirmation keeps the pending
fence. A conditional write asks K for expiry again before publishing.
The host places owned guards in Rust slots and drops the lease at release
or return. K compacts the retained spans into a new bank at the call
boundary. This uses considerably more copying than the original. A trap
has no recovery protocol beyond discarding the call and reloading durable
state. No timing or allocation claim is made about the integrated path.

## Call traces and mutation sampling

The journal in oracle/traces.rs wraps the original memory lease. It records
ordered reads, writes, leases, confirmation, exchange, installation and
flight attempts. Eight traces compare retryable and terminal exchanges,
cancellation, a login, a sign-out and a refresh followed by reload.
The K double supplies deterministic entropy, since random bytes differ
between real runs. Each trace checks the observed error, publication,
generation, revision and turn. The native suites additionally check names,
values and concurrency. They remain the only evidence for many fault paths.

The first kmutate sample (one fault per implementation file, default seed)
missed the empty callback code, retry after a fence, empty tagged access and
non-Bearer token type. New tests refused all four on rerun. See
oracle/kmutate.tsv. This is a sample, far short of exhaustive mutation
coverage. The regular gate replays explicit seeds in oracle/mutations.tsv.
The optimized grammar harness compares a million inputs per reader for
five families. These grammar distributions do not span arbitrary URLs or
serde values. They exercise output and refusal, not allocation failure.

## URL normalization and detached state

The joined module now uses the grants host parser and Unicode tables.
The build selects complete private declarations from the grants snapshot
and excludes the unrelated grant-origin policy. The session stores K's
canonical endpoint bytes. The host creates a typed Url for TokenTransport.
K maps malformed percent-encoded UTF-8 to the replacement character,
compares normalized callback paths and removes default ports and dot
segments. Five Rust URL outputs cover numeric IPv4, IPv6, IDNA, path and
query spelling. The grammar additionally compares both accepted endpoints.
This supersedes the first URL trial. The grants Unicode workspace and
portable u32 lengths still limit the input domain.

A refresh first cloned the whole controller bank, accidentally retaining
pending data and transient timing in equality. The detached K bank now
contains only the committed login, client and endpoint. A private test
checks the copied range. An error returned by a custom transport can
carry a static diagnostic. The adapter keeps that borrow through commit.
The integration run after these changes passed 85 plus 32 tests.

## Host resources and storage faults

The outer refresh loop now accepts commands from oa_route for preparation,
send, sleep, commit, reload and disposal of a stale answer. The host
stores the move-only flight handle while the K plan counts attempts and
selects their delays. The loopback target, original authority, content
type and Accept bytes come from oa_http_request. The platform performs
a direct POST and supplies trust verification. The extra detached.rs
probe compares the public API in both builds, including the refresh
error, endpoint text, equality, encoded replacement byte sequence and
authorization URL.

An additional 74 Rust traces interpose locked, I/O and busy failures at
18 sign-in and sign-out effects. Ten writes also report an uncertain
commit after changing the memory store, with both successful and failed
durability confirmation. The first run reported 80/82. Traces 61 and 71
failed on all three builds. After the first deletion failed confirmation
and the second succeeded, the saved error was treated as a new uncertain
write. The slot continuation now records that the deletion is complete.
All 82 traces then passed. The last mutation restores the stale action.
These doubles cannot establish filesystem or crash behavior.

## Ownership audit

After a successful exchange followed by a retryable storage failure,
the old bank still held the verifier. A sent refresh also retained its
request form until the completion was dropped. The final compaction rule
keeps a verifier only while awaiting the exchange, and a refresh form
only while the request is unsent. A private case checks both byte ranges.
Release means the allocation is dropped. No memory erasure guarantee
has been established. The state comparison visits every byte of equal
length inputs. Its machine-code timing has not been audited.

Exact3 dependencies are caller-supplied backend implementations and
the application-name predicate. The latter comes from secrets/lib.lsrk
and the text helper in secrets/vendor/grants. The IPv6 helper under
vendor/secrets/local.lsrk is grants/local.lsrk. Base files now match
snapshot 006. The other grants files provide host parsing, Unicode
mapping, Punycode and digits. No vendor file was edited. No replacement
backend or temporary Exact3 implementation is shipped. The memory
journal is an oracle double only.

The local K alternatives to external crate operations are the SHA field
framing, URL-safe unpadded Base64, query and form codecs, callback tuple
comparison, equality reduction, JSON schema visitors, canonical record
writer, and the HTTP request/response policy. getrandom, wall time,
delays, TLS and actual POST calls cross the host boundary. The adapter
also projects native enum and borrowed types. The harness uses a subset
workspace because the original workspace resolves an unrelated offline
Git package. The original Cargo package source files are copied without
changes before the reference run.

The portable vector suite samples fixtures and boundary cases. The
unmodified Cargo suites provide case-by-case integration evidence for
every enabled test. There is no separate portable transcript for each
individual Cargo test, especially the concurrent and real network
fixture tests. The 24 excluded file tests and unsampled mutations remain
evidence gaps. The mutation log records original line numbers per run.
A later edit can move the same expression.

## Timing and memory

The second [paired sample](oracle/final-bench.csv) repeats the original
workload. Across eight rounds, Rust's median elapsed time per identity
was 159 ns and K's was 289 ns. The median of the eight paired K/Rust
ratios was 1.81. Both processes in the two benchmark runs reported
5,616 KiB peak RSS each for the combined workload. The host was shared
and verification work ran concurrently. These observations do not
isolate the cost of the generated ABI, the extra UTF-8 check, or the
hash loop. No end-to-end speed or memory improvement is established.

## Shared snapshot refresh

After merging port/exact3 at aa1a78cb3, all nine base dependencies
were copied from snapshot 006 together. This keeps the JSON cursor and
strict Unicode escape rules paired with their radix reader. The grants
origin and Unicode files were refreshed as well. The new Unicode helper
can stream long labels that map entirely to ASCII. All 17 vendor files
matched their upstream sources byte for byte. The existing ASCII form
codec keeps its application/x-www-form-urlencoded space and plus rules.

The [006 benchmark](oracle/benchmark-006.csv) used the same workload.
The median was 158 ns per Rust identity and 289 ns per K identity. The
median paired ratio was 1.84 and combined peak RSS was 5,600 KiB. K
was slower in each pair. The shared host and verification work still
limit the interpretation of this measurement.

## Final verification

The post-merge [evidence](evidence.json) records 2,183 Lean-approved
sites and 1,417 residual checks. All 271 differential vectors, 82
journal traces and 13 private cases passed on the three K builds and
Wasm. The check rejected 20 explicit mutations and matched five
million generated parser inputs. Both native builds passed the same
85 OAuth and 34 Apple Auth tests, including the two normally ignored
Swift host cases. The separate refresh probe matched. Disabling the
dispatcher caused the expected assertion failure. The test files and
the dependent's Rust sources matched the pin byte for byte after the
overlay run. The limitations above still apply.
