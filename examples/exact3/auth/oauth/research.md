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
six families. These grammar distributions do not span arbitrary URLs or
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

## Audit pass

The first audit looked for dynamic byte comparisons, undeclared calls,
duplicate definitions, arithmetic with f32 literals, i64 slice arguments,
arena capacity and oversized Wasm locals. The joined K uses no f32
arithmetic, i64 slices or arenas. The seven dynamic comparisons have
length guards. The tests now distinguish equal-length query keys and
values, callback targets, credential tags and different byte ranges.
Joining rejects duplicate declarations. Wasm uses a 2 MiB stack, including
space for two 32,769-byte body-limit test arrays.

An earlier Rust shim kept the endpoint strings, selected help text and
sampled the clock at each step. K now stores normalized endpoints beside
the raw identity fields, renders validation messages in order and issues
a clock request at the continuations that consume a timestamp. The
installation predicate checks expiry again inside the lease. A detached
send keeps the original flight while K accepts an exchange completion
and requests the receipt time. HTTP send failures, unreadable bodies,
status refusals and token replies pass through distinct K transitions.

An earlier sweep of 40 faults in each of 11 files produced 327 immediate
refusals. Reports in oracle/sweeps now cover the update 4 run. Some rows
list the same operator several times without a column. The replay script
tests every matching position in that source line. The current counts
are in REPORT.md. The surviving edits and their arguments are in
mutation-survivors.tsv. These samples leave other possible faults untested.

The callback grammar uses a seeded choice of targets, query spelling,
conflicting fields, malformed UTF-8 escapes and state substitutions. It
uses the real pending state from each unmodified controller. A capturing
transport refuses the grant after recording the decoded code. The test
compares that code and the public error with the K continuation. This
brings the release comparison to six million generated inputs.

An initial call trace found no calls to try_read_secret_for_header or
received_at in the enabled tests. The additional public probe checks a
token already expired when delivered, a successful nonblocking header
read and a busy lease. A separate scratch build records the entries.
The bypass controls change one generated binding at a time to return
without calling K, and require a previously successful test to fail.

The first file-store diagnostic checked only that the types compiled.
On Apple the public constructor actually returns Unavailable. The
host probe now calls it and requests a lease on hosts that support it.
The unmodified Linux-only umask test and 23 other platform-gated cases
remain outside this machine's integration evidence.

## Verification

See [the run record](evidence.json) for both pins, the actual commands,
the generated input counts, public entry list, bypasses, platform spans
and the two named test inventories. The archive proof and coverage totals
are in [REPORT.md](REPORT.md).

## Independent audit follow-up

The compiler pin identifies the supplied binary, while the integrated
tree may already contain later compiler changes. Comparing Git paths
between those revisions prevented a valid run from even starting. The
gate now records the executable digest on every full run. Vendor checks
are independent of Git metadata. In particular, secrets uses the text
helper from its own vendored grants snapshot. The independent grants
text helper differs. The full origin map is in [vendor.json](oracle/vendor.json).

The Rust audit generator records committed revisions at four neighboring
nanosecond values, seven cleanup lists, four wire objects and two signed-in
states. A malformed cleanup list also fails in the enclosing object parser.
The direct field test observes its failure sentinel before that second
refusal can mask a change. The installation tests observe both inactive
slot names in order. A digest test changes the last byte of a matching
nonzero-offset span for both access and refresh checks.

Field validation now streams UTF-8 slices through the same K scalar
visitor used for framed configurations. K distinguishes blank so far,
nonblank and invalid. The adapter splits only on character boundaries.
Separate u64 size calculations protect the u32 ABI before copying scope
frames or allocating scratch. The [limits](BLOCKERS.md) explain the two
remaining production gaps. The new Rust substitute controls are built
only in the instrumented workspace after the reference and overlay
suites. Both require the selected test to succeed with the control off.

## Update 4 measurements

[The update 4 sample](oracle/benchmark-update4.csv) alternated eight
pairs of 20,000 account keys. Median elapsed time per key was 392 ns
for Rust and 773 ns for K. The median paired K/Rust ratio was 2.43.
Peak RSS was 5,584 KiB for the combined process. Shared host load and
the concurrent gate varied across pairs, particularly the second one.
These samples cannot establish a compiler regression or a performance
improvement across the OAuth API.

## Update 7 session storage

The previous adapter framed each scope with a Rust little-endian length
and allocated space for all of them inside each controller work buffer.
K now owns a 64-bit output cursor and writes the encoded form in bounded
windows. The adapter supplies byte storage and borrows pieces of the Rust
strings. The form encoder accepts a split inside a UTF-8 sequence because
it escapes individual bytes. Validation separately uses scalar boundaries.
The same suffix survives sign-in cancellation and reuse. K also decides
whether to loan a name or callback before the host copies it. The public
probe compares two sign-ins on a scope split inside a multibyte character.
All 85 enabled OAuth tests passed the session overlay. The 40-change
sweep found two survivors. An exact-fit base URL test rejected one and
the other is equivalent at seven bytes. The client ID still occupies a
single span in the controller bank. See BLOCKERS.md for the boundary.

## Update 7 configuration checks

The previous adapter added up all four URLs and substituted an empty
URL if the combined request exceeded capacity. K now sizes each role
from its scheme, authority and form rows. A long path alone adds no
scratch. Validation reuses the same target, form and host readers as
controller construction. The adapter lends the requested space and
maps K's returned diagnostic bytes to the static references required
by AuthError. The OnceLock cache is gone. Validation still has the
single-slice limit described in BLOCKERS.md.

The original callback-scheme and endpoint generators now exercise the
new entry with the exact scratch size it requests on every input. They
still compare the other entries and canonical outputs. A seventh seeded
generator creates one million scope lists including empty lists, empty
fields, control characters, Unicode, reserved punctuation and mixed
lengths. It compares K against the unmodified Rust constructor and
sign-in URL, including refusal text. One- to nine-byte loans exercise
splits within UTF-8 and percent encoding. All seven families matched
in the release comparison. No OAuth API in this crate takes a float.

[The update 7 benchmark](oracle/benchmark-update7.csv) alternated eight
pairs of 20,000 account-key computations. The medians were 186 ns per
key in Rust and 425 ns in K. The median paired ratio was 2.00 and peak
RSS for the combined process was 5,600 KiB. Shared load varied across
rounds. The measured function excludes the changed controller and URL
paths.

The URL module's 40 sampled edits initially left three survivors. A
banned callback with a query and a valid custom path that resembles
a numeric domain rejected two. Assigning an equal buffer size to
itself remains equivalent. The original sweeps and column replays for
the other 11 modules retain their update 4 pin.

## Independent audit, round 2

The reviewer distinguished three more faults. The public Rust probe
in [review.rs](oracle/review.rs) signs the same identity into two memory
stores and changes only the record after answering the first request.
Using the two emitted rows in K proved that an equal turn with a different
refresh hash is foreign. The original and overlay both returned
StaleGeneration and left the second record untouched. A separate native
build changing the comparison to greater than or equal returned
`Ok(Superseded)`. Removing either empty-port branch failed three new
portable cases. The other endpoint cases distinguish absence, zero and
one. Four long-label cases now exercise the Unicode reader on Wasm too.

The transport now borrows the authority from the typed URL and reads
the suffix in bounded windows. Header scratch is independent of path
length. K selects a borrowed HTTPS address or provides the replacement
prefix. Public tests put an invalid fragment in the second window.
The original account-key function has an explicit 32-bit field limit.
Preserving it avoids fabricating an encoding for a field with no valid
length prefix. No 4 GiB allocation was made.

All seven variable comparisons now use bounded views and the vendored
byte loop. No disagreement was observed with the preceding compiler
intrinsic. The new tests and the comparisons are independent changes.
In the five new sweeps the fast stage refused 175 of 200 mutations.
The remaining fixed vectors refused 18 more. Of seven initial survivors,
three were caught by tests for undersized token scratch, an incomplete
object and a malformed ignored value. The other four are documented in
[mutation-survivors.tsv](mutation-survivors.tsv). A historical result
for a different compiler or different shared code is not a new run.

Source timestamps matter in scratch. After the instrumented Rust pass,
Cargo reused a library containing OA_RUST markers when a new copy
preserved older timestamps. The vector byte comparison caught the extra
output. The driver now touches the copied sources before the reference
build. An early version of the Rust fixture also needed an explicit
lifetime binding the controller to the store (E0106). A generated
Unicode case initially encoded two bytes as two separate characters.
Writing literal K byte escapes corrected the fixture.

## Query validation after round 2

Rust clean_query consumes decoded names only. K now scans past values
without reserving space for them. In the public probe a single 1 MiB
callback value validates, then a second name with the same spelling
after decoding fails. K compares the scheme against Rust with the new
workspace size on one million generated callbacks. Full callback
processing still needs values, so its decoder and the original exact
capacity cases remain. The new tests also distinguish a query ignored
by an issuer from one checked by an authorization endpoint. The new
sweep rejected 38 changes immediately and a long-key test rejected a
39th. An assignment of an equal buffer size to itself is equivalent.

## Session input and compaction after round 2

The stored-record reader and both refresh and sign-in receipt paths now
use the same K input loan as ordinary controller arguments. Reservations
are fallible. Compaction edits a private copy of the offsets and publishes
the matching bank and offsets together. A sent request already consumed
by K can retain its intact old bank if a smaller allocation fails. A raw
record or configuration still needs to fit the controller bank. This
change removes unchecked expansion at the bridge without establishing
parity for out-of-range configurations.
