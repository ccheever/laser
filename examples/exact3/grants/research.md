# Grants port observations

## What the results establish

The K library has 3,506 source lines in 19 modules. It handles all the
recorded inputs from 56 original unit tests, 155 fixture specifications
and 158 fixture requests. The sweep also includes boundary values,
missing graph references, simultaneous policy changes,
JSON scalar boundaries and deterministic inputs from seed 3650401. The 3,144
observations include nested calls within individual tests.
The collector builds a scratch copy with hooks at function entry and at
the filesystem callback. It links the original crate separately for
answers and checks that the new JSONL matches the committed file byte for
byte. There are 24 root tests, 10 policy tests, seven quoted tests, five
subsumption tests, three each for local, presence and process, and one
for SHA-256.

The generated 118 batches return the first mismatching one-based vector
index. Three K-only cases check unpublished rows and retry, all stream
splits of a 130-byte message, and a refused second policy append followed
by retry. The native production module verified with Lean. Of 3,040
sites, 1,771 were approved and 1,269 retain checks. No functional
postconditions are claimed. [Evidence](evidence.json) records each
rung, both pins, source and vector hashes, tag counts, Wasm results and
the first failing event for each line of [mutations](oracle/mutations.tsv).
A compile failure, trap without a vector mismatch or surviving change
cannot pass the mutation runner.

The extra release-mode comparison uses seed 0x36451 and tests 4,096
service types, 4,096 addresses in both loopback modes plus metadata,
1,025 SHA lengths and encodings, 2,048 path spellings, 512 ten-line
process specifications, 2,048 presence sequences and nine origins.
This sweep is native-only and separate from three-arm replay.

The integration workspace runs unmodified test bodies. The first trial
redirected four modules and valid_name. The current trial also redirects
presence, subsumption, PathPrefix and the main grant parser, permissions,
mapping and projections. All seven quoted tests exercise those paths.
The remaining Rust lib.rs and policy code receive no integration credit.
The 80 unit and three seeded exact-secrets tests establish compatibility
only for the grant operations they call.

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
as the path stack. The SHA state occupies 104 bytes. Presence fits one
u32. Ordered linked object keys and insertion-sorted grants can take
quadratic time. Indexed process queries rescan the input. The policy
hash uses a caller-sized label buffer. A fixed 4,096-byte staging limit
on policy labels was removed, and OTA refusals now write directly to
the caller's output.

Local helpers cover UTF-8, Rust whitespace, strict IP addresses,
Windows names and UTF-16 length, URL authority parsing, RFC 3492
encoding and delta checks, JSON strings, integer budgets, ordered maps,
sets and SHA-256. No other workspace dependency was ported. The merged
base directory had no numbered snapshot for adoption. Its JSON and
digest entries were listed as planned. Compiler update 1 allows shared
integer record declarations, but functions exchanging gr_Grant, gr_Doc,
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

Separate compatibility probes found remaining differences. The URL
probe below uses a combining acute accent after the letter e.

```text
https://éxample.com
Rust Ok("https://xn--xample-9ua.com:443")
K Ok "https://xn--example-tge.com:443"

{"version":1.7976931348623158e308}
Rust "invalid grants.json: number out of range at line 1 column 33"
K "grants.json requires integer `version: 1`"

{"version":1e99999999999999999}
Rust "invalid grants.json: number out of range at line 1 column 23"
K "invalid grants.json: number out of range at line 1 column 30"
```

The parser handles the exercised percent escapes, special schemes,
width mappings and invalid encoded labels. General WHATWG normalization,
IDNA mapping, Unicode composition and contextual checks remain incomplete.
The encoded-label scratch holds 256 Unicode scalars. Host decoding for
escapes and width mapping uses 4,096 temporary bytes. The JSON scanner
estimates the binary64 overflow threshold with decimal digits. The
pinned serde_json conversion rounds before applying the exponent and
can diagnose overflow earlier. Both versions reject the two version
fields above, but the error differs. Range classification can also
change which error is reported first in a larger document.

The public Rust policy structs also allow programmatic values outside
the validated v1 schema. In particular arbitrary operation strings may
contain the compact list separator and arbitrary diff fields may carry
tabs or newlines. The document representation and the adapter do not
provide lossless construction and round trips for that entire domain.
The harness transports already typed grants by unambiguous labels in
this corpus. It projects the app labels for parse-only vectors and
compares both digests, allowed edges and exact errors for resolution.
Policy tests passing in the staged Rust workspace are insufficient for
a policy integration claim. These limits rule out production adoption.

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

One `./check.sh bench` invocation ran `sha256_4096x4096` on the shared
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
Origin parsing still shares the limitations of the lib.rs implementation.

The first unsupported-method mutation bypassed the guard, trapping with
`integer overflow: -1 outside Scalar(U32)`. The initial evidence run
refused publication with `assert len(refused) == len(mutants)`. Changing
the mutation to reject GET produced a nonzero mismatch on all three arms.
The original trap remains in the lane log. The unmutated code passed.

## Host normalization follow-up

The joined module now uses the unchanged base 002 text snapshot for
validation, byte comparison, scalar decoding and ASCII case conversion.
The base JSON reader lacks serde_json error positions and the digest
module lacks incremental SHA-256. Both needs remain local.

The pinned ICU4X 2.4.0 and idna_adapter 1.2.2 data are committed as
`ucd.lsrk`. The offline extractor in `oracle/unicode.inc` enumerates
Unicode scalars, combining classes, canonical pairs and contextual flags.
It never calls a grants API and runs only when revising the data. K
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
left the new framing confined to the policy protocols. The first replay
build also diagnosed LSR0010 for mixed precedence in a presence word.
Parenthesizing the arithmetic fixed it. A second runtime comparison covers
all 32 combinations of nonempty diff categories, 80 single-field budget
pairs and four constructed public policy transitions with empty names,
NUL bytes, tabs, newlines, commas and non-ASCII text.
