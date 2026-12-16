# Fetch port observations

## What runs

The native adapter replaces the seven source modules in a scratch copy.
It retains each original test file and the inline test module verbatim.
It calls two K static libraries at run time. The selection library uses
a word arena and byte arena lent as slices. The diagnostic library uses
owned Arena values. No HTTP request leaves the harness. The fixture
seals are test values.

The selection is a stack machine. Path prefixes share a trie. A repeated
key clears its entire mapped subtree. List frames record their old
cursor, skipped rows, prefix and shift state. While validating each list
K records positional sharing for the places query. Only a remap needs
a further identity walk. K returns held handles so Rust can clone the
right allocation. A change to the original traversal that examines
all the rows again still fails the upstream comparison law.

Space refusal discards unpublished state. The adapter can enlarge the
loan and retry. The seven reader counters now include aborted attempts.
The normal list preflight uses space proportional to input size, even
if the projected list is small. A non-list call starts with 8,192
words and 8,192 bytes beyond its inputs. Values, frames and alignment
make those sizes poor estimates for arbitrary schemas. Repeated selected
members can leave inaccessible values in the loan until return. The
original hostile suite checks the observed peak on a 256 KiB stack.

## Borrowed dependencies and limits

* Base 006 supplies UTF-8, radix, number and JSON helpers. The core-http
  K reader emits bounded string runs and controls consumption. The
  base_quad forwarding function maps its older helper name to
  base_hex4_strict. The general base_hex4 now accepts a leading plus.
  The lexical grammar belongs to the fetch crate. Its conversion uses
  base_jpower and the same bounded decimal prefix strategy as the
  JSON parser. K num writes JavaScript numbers.
* The local fields.lsrk implements the needed subset of plan collection
  pointer parsing. The envelope generator in plan does not expose a
  callable parser. Types and field spans are a private transport in
  types.lsrk. Frozen plan and core declarations are vendored unchanged.
  The host transports rows and names. The K graph builder in js/value
  checks depth and malformed edges. K owns the request signature,
  conformance, resource ID conversion, landing shape and run words.
  The Rust bridge binds const callbacks and constructs the caller's
  Failure and Value representations from returned tags.
* The refreshed js/value implementation supplies projection and GraphQL
  diagnostics. Its native Arena representation cannot be exported to
  freestanding Wasm. See repro/arena.lsrk. The portable library uses
  caller slices. repro/fuel.lsrk isolates the Pilot step ceiling.
* The grants snapshot supplies Unicode mapping, contextual and bidi
  checks, NFC, Punycode, IPv4 and IPv6. The fetch parser applies the
  strict authority rule before preprocessing. URL normalization tests
  include width mapping, decomposed text, malformed labels, ports,
  slashes and escaping. This is a fetch-specific parser. Unusual schemes
  and their combination with control characters remain less exercised
  than HTTP and HTTPS. URL preprocessing and host normalization now
  borrow separate input-sized slices. The old 8,192 byte host buffer
  and 16,384 byte clean buffer could reject larger requests. The
  differential includes a long percent-decoded ASCII name, a long
  path with a backslash and labels with 1,000 and 1,001 code points.
  The grants label limit corresponds to the Rust IDNA implementation's
  PUNYCODE_ENCODE_MAX_INPUT_LENGTH of 1,000 for non-ASCII labels.
  The wire format still uses u32 indices. Multi-gigabyte inputs,
  adversarial Unicode expansion and allocation failure remain unproved.
* The bridge assigns an index once per heap allocation. K compares those
  indices, inline bytes or scalar bits. The private equality test uses
  the same K code. Injected test policies identify the paths that scan
  or convert through a private Reader, with dispatch in fetch_policy.
* The silent-result audit found generated comparisons in oracle/extra.py
  and oracle/run.py. Both emit byte literals. The gate checks
  the actual generated needles and unique top-level declarations.
  Neither joined library uses Slice[i64]. The base floating constants
  have explicit types. Wasm builds reserve a 1 MiB stack.
* Updating the native dependency initially produced unknown K function
  `jv_publish`. Including the owner modules resolved it. Linking both
  libraries then reported `rust-lld: error: duplicate symbol:
  laser_base_validate`. Making a declaration private still emitted
  that symbol. The native join now namespaces the base symbols and
  leaves the copied files unchanged.
* All 62 vendored K files matched the corresponding files at the
  coordinator merge e576ba656, using base/snapshot/006 for the base
  modules. The new grants snapshot checks mapped ACE prefixes. Joining
  the whole policy module failed with “fetch.gr_origin ... Lean cutpoint
  check failed. Function not proved” and the same for gr_origin_of.
  Fetch never calls either policy. The join imports the seven address
  codecs it uses verbatim. An initial join expression reported
  “re.error: missing ), unterminated subpattern at position 22”.
  Correcting its escapes fixed the import. The smaller verification
  count follows from excluding the unused policy functions.

## Evidence and misses

The Rust control runs the original crate. The URL oracle also links
that crate directly. A second Cargo workspace adds observers to test
callers, preserving original implementation bodies. The private page
observer also reads rows before a refused token. Thus those row values
are supplementary to the public failure. Request vectors include
header order, JSON, GraphQL, test seals, line breaks and refusal text.
A fixed LCG seeded at 41 augments the upstream examples.

There are 464 selection frames, 415 distinct packed frames and 352
distinct compact cases under laser test. The larger cases run in native
and Wasm and through the original suites. Pilot's five-million-step
ceiling rules out the million-number array and other giant inputs.
The three-arm filter is conservative. Duplicate rows and large bodies
do not each have a separate Pilot execution. The comparator checks raw
float bits except for NaN sign and payload, value order, spellings,
reader counters, credit and failures. Both NaN operands match by class.
The K comparison probe also distinguishes signed zeros and infinities.
Listed calls have no public Counts, so the upstream traversal law and
the landing values carry that evidence. The test harness regenerates
the large binary cases from the pin. The committed index binds their
inputs and outputs with hashes.

The mutation harness clones each changed K function and only the
callers that reach it, with a suffix per seed. The other functions are
shared. Each clone gets the original Rust answer. Only explicit false
results on all three arms qualify. A compile error, timeout, trap or
unrelated failed test earns nothing. A digit mutation initially survived
the 01 example. The 1. case tests that particular branch. The first
batch included a second fetch_u32 definition and failed compilation.
The generator now splits functions at the next top-level declaration.
Mutation coverage remains sampled, especially for URLs, rare decimal
rounding, nested constraints, invalid plans and memory pressure.

An early fixture for a JSON body failed during request harvesting.

```text
test harvest::requests ... FAILED
CompileError { pass: "lower", id: "source-line", message: "`source load` sends a body: name its `method`"
test result: FAILED. 31 passed; 1 failed
```

The generated source now declares POST for that request. No original
test was changed. The early core-plan library run with the incomplete
adapter also reported “169 passed; 26 failed” and the census binary
reported “0 passed; 1 failed”. Only the census failed on the later
run with the corrected adapter.

Early adapter failures included the following output.

```text
test result: FAILED. 15 passed; 15 failed
100 rows project
left: (None, None)
test result: FAILED. 27 passed; 3 failed
left: Some("it failed")
right: Some("read: offline")
```

A closing envelope had overwritten its selected child. Restricting
publication to the target fixed this. K now produces request refusals
and page error records. An early Wasm comparison found eleven
differences. Resetting GraphQL pass state and observing pre-refusal
rows and page status independently fixed them. The initial paired
workspace run hit E0463 in an origin doctest while a second workspace
used the same Cargo target. Integration now has a separate target.

Two additional dependent experiments remain unsuccessful at this pin.

* exact-core-plan ran 457 successful cases and failed its census.
  The pinned reference gives the same failure. Both generated ledgers
  are byte-identical with 83 apps versus the checked-in 80.
* exact-core-link fails to build the style, calls, branch and panel
  example fixtures. Running only tests hits the same error in unread.
  Neither experiment is part of the passing engine-origin gate.

```text
census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-link/tests/fixtures/products/unread.expr:1:1
```

## Generated comparisons and repairs

The generator advances a 32-bit LCG from 0x9e3779b9. It constructs
rows, errors, numeric spellings, invalid bytes, depth boundaries,
string escapes, held values, page budgets, cursor tokens, Links and
requests. The Rust executable links the unmodified reference rlib and
the adapted K libraries. Each iteration calls both on the same input.
The public counters that disappear outside test builds are checked
by the separate fixture replay. The generated inputs vary data within
two saved plan shapes. They do not sample all possible plan graphs.

Two earlier generated runs reported differences.

```text
DIFFERENCE page row 171986 seed 4180347942
{"ignored":4180347942,"items":
DIFFERENCE spelled row 54 seed 1536846746
<custom://[:::]/1536846746>; rel=next
```

The first body has a newline after the opening brace and ends at the
colon. Rust charged the reached page leaf before reading its value.
With zero credit the limit wins over the malformed JSON. The new
reader probe checks that order and the reverse outcome with credit.
The second case exercised the custom-scheme origin parser. Invalid
IPv6 returns zero, which must be checked along with output overflow.
The opaque-authority probe includes both valid and malformed literals.

For bypass testing the generator builds a second adapter in scratch.
A separate environment switch returns early from one entry at a time.
The harness checks that an unmodified run of that build succeeds and
that every switch produces a reported difference with exit status 2.
Over 32 ordinary iterations of that build the generated bindings log
successful K calls after the status check. The harness requires the
expected calls for each entry and stores them in evidence.json.
The million-iteration run uses the ordinary uninstrumented bindings.

The adapter checks cumulative packed ends and slice lengths before
narrowing. A host probe covers u32::MAX, the first overflowing end
and usize overflow. K probes exercise plan offsets, exact and short
storage, 4,096 and 4,097 cursor bytes, competing request errors and
page error precedence. The supported boundary is the upstream typed
plan API. Invalid raw indices into unrelated host tables are outside
the transport contract.

## Audit repairs (compilers 91ed8193 and 335a4d45)

Two audits refuted the port: AUDIT.md on 91ed8193 and AUDIT-2.md on
2f0700f0. Each wrong answer they reported is now an input in
`oracle/regressions.rs`, compared with unmodified Rust inside the check.
I watched each input fail before its fix. AUDIT-RESPONSE.md lists each
finding, its change and its covering check.

The URL code was the largest miss. The earlier `url.lsrk` approximated
WHATWG parsing for http(s) and failed on backslashes, on a special scheme
without `//` before a later `://`, on userinfo, on `..` after a drive
letter, and on an empty port before trailing C0. It now follows url
2.5.9 state by state. The work splits into special, file and opaque
URLs, with the userinfo, path, query and fragment encode sets, default
ports, and the drive-letter rule. The raw `authority_ok` check runs
before trimming, as in Rust. Every probe expectation was checked against
url 2.5.9 output, and the grammar comparison found one more difference:
the origin of a target whose path held `user@host`-like text kept its
userinfo. `fetch_origin_copy` now drops it.

Request bodies were validated and emitted in sorted key order. Rust
validates parameters and record fields in declaration order and inserts
them into a `serde_json::Map`, sorted, last duplicate wins. K now checks
in declaration order with an explicit stack (`fetch_check`). It then
emits from a stable bottom-up merge sort of field indices (`fetch_sort`)
and skips earlier duplicates. The merge sort replaced repeated minimum
selection, which was quadratic. On reverse-sorted numeric parameters
(TIME=1 regressions, median of nine alternating calls per side, shared
machine at load average about 100 on 96 cores, three runs):

| N | Rust ms | K ms (now) | K ms (AUDIT-2) |
|---:|---:|---:|---:|
| 200 | 0.037–0.060 | 0.158–0.247 | 2.127 |
| 500 | 0.090–0.119 | 0.376–0.500 | 9.964 |
| 1000 | 0.181–0.282 | 0.835–1.225 | 36.142 |
| 2000 | 0.355–0.527 | 1.703–2.536 | 135.220 |

K now grows with N as Rust does, but takes 4–5 times as long. The K
path includes encoding the arguments into words. The adapter also starts
the body buffer at 256 bytes and doubles it, rerunning the whole build
on each capacity status: about seven times at N=2000.

The third audit (P1) measured long request strings at 50–84 times Rust's
time, the cost of those reruns. On 3214567e the adapter lends room for the
whole request on the first call: six bytes per argument byte (`\u0001`),
eight per word and 256 more. It sizes `order` at two entries per field row.
K still returns only "more room", so templates that repeat an argument
still retry. Same TIME=1 rule, three runs of the clean check's binary,
load average 178–237 on 96 cores:

| input | Rust ms | K ms | before |
|---|---:|---:|---:|
| F6 reverse 200 | 0.061–0.062 | 0.147–0.161 | 0.158–0.247 |
| F6 reverse 500 | 0.146–0.152 | 0.417–0.446 | 0.376–0.500 |
| F6 reverse 1000 | 0.289–0.311 | 0.781–0.840 | 0.835–1.225 |
| F6 reverse 2000 | 0.572–0.628 | 1.612–4.473 | 1.703–2.536 |
| P1 string 4,000 × `\u{1}é"` | 0.031–0.032 | 0.086–0.093 | |
| P1 string 1,600,000 | 18.0–30.3 | 36.5–91.6 | 322 (Rust about 11, one run) |

K is now 2–3 times Rust on these inputs, except one 4.5 ms reading at
N=2000 under that load. The remaining gap is the argument encoding and
K's byte-at-a-time escaping. I have not separated the two.

The same audit measured IDNA hosts at 7–52 times Rust. Here the three
regressions take:

| host | bytes | Rust ms | K ms |
|---|---:|---:|---:|
| 10,000 × `é` + `.com` | 20,013 | 0.260–0.277 | 1.318–1.409 |
| 4,000 × `é.` | 12,012 | 0.511–0.542 | 1.637–5.221 |
| 40,000 × `a.` | 80,012 | 0.835–0.868 | 1.243–1.271 |

That is 1.4–10 times. The adapter lends four bytes per input byte and
doubles on K's retry status, while `fetch_host` asks for 32 bytes per byte
before a non-ASCII host. So the first call always retries. Lending 32
bytes per byte up front gave no clear gain in one measurement and
zero-fills more memory, so I reverted it. Answers agree on all three.

`oracle/grammar.rs` is a seeded grammar for URLs, Link headers, request
plans (cyclic and duplicated shapes, NaN and mismatched values) and typed
GraphQL replies. It runs 1,000,000 inputs per entry against Rust. The
kmutate sweep then found weak spots that no vector reached. These were a
spelled number overflowing the byte arena, the 4,096-byte reply cursor,
the bytes reported when a list frame does not fit, reason texts for
codes 7 and 8, template parameter names, equal-length origins, a
valueless Link parameter before a comma, and a missing comma between
links. Each now has a probe, checked against Rust where Rust has an
answer.

## Timing and memory

Both trials use eight alternating pairs and compare every result.
Allocation is cumulative bytes from the Rust allocator, including the
lender's output Vec. It excludes stack space and does not measure RSS.
The original ASCII baseline in oracle/bench.csv used 24,500 operations
per arm. Rust took 12.77–13.38 ms and allocated 1,045,000 bytes. K took
3.73–3.81 ms and allocated 713,500 bytes. This predates wider escaping.

The current workload in oracle/bench-wide.csv is every row of
oracle/urls.tsv: 138 inputs, now including the audit URLs and a host of
50 × `㍿.` that expands past the first loan. Each round visits them 500
times, 69,000 normalizations per arm, on 335a4d45. The K arm lends as the
adapter does: four bytes per input byte plus 16, doubled on each retry.
Rust took 27.6–51.3 ms per round (median 28.6) and K 37.7–67.0 ms
(median 41.9). K was slower in all eight pairs, by 8.7 to 21.8 ms.
Allocation was 6,731,500 bytes for Rust and 56,081,000 for the K path.
This is a regression from the earlier approximate parser, which took
52.72 ms against Rust's 58.43 ms on 95 inputs, and from its 11,613,500
bytes. That parser gave wrong answers on the audited inputs. The new one
writes into three lent slices sized for the worst IDNA expansion
(`fetch_host` asks for 32 bytes per host byte before a percent-encoded or
non-ASCII host), and the lender zero-fills them on every call. A K-side
size estimate, or a lender that reuses one scratch allocation, would
remove most of the allocation. Neither is measured yet. The machine was
shared (load average 85–100 on 96 cores), and the first rounds of each
arm were slower.

## Authoring

The port retains a deterministic join for mutable reader state and
the dependency graph. This predates multi-file record calls in the
current compiler. Repeating edit before each slice avoids inferring
a read-only parameter. A nonzero-start for loop following edits to
its lower bound failed the Lean cutpoint check. A fresh while cursor
passed. Earlier compilers accepted a duplicate name until C emission.
The current pin rejects duplicate functions at the declaration.
The generator also checks all top-level names.

The separate kmutate sweep samples 40 changes in each of 11 modules.
The reports record 424 refusals and 16 equivalent changes. Each file's
report names the compiler it ran on: select.lsrk was swept again on
3214567e after its new probe (40 of 40 refused), and the other ten keep
their 335a4d45 samples, since their text, vectors and tests are unchanged.
After the URL, Link and request rewrites the first sample let 31 changes
through: 11 in request.lsrk, 6 in url.lsrk, 5 in link.lsrk, 3 in
select.lsrk, 3 in bound.lsrk, 2 in fields.lsrk and 1 in listed.lsrk. The
six in bound, fields and listed were already recorded as equivalent. New
probes refuse 15 of the rest. The other 10 are equivalent changes: FETCH_NONE propagating
through appends that refuse it anyway, a digit count that is never
zero, and URL shapes that cannot occur. Each remaining equivalent change
has an argument in mutation-survivors.tsv. The check verifies the
committed reports against the sources and the pin with oracle/record.py.
The new diagnostic sample first let five changes through. Restricting
the parser pool and diagnostic output in tests, comparing an exact
33-byte write and checking one error object in both GraphQL and plain
JSON modes caught all five in isolated reruns. The production parser
retains a growable pool.

The previous explanation for listed.lsrk line 153 overlooked the
swap removal of a skip. With held [A, B, B] and new [C, C, C, C, A, B],
a spurious skip at index 3 changes the order after matching A. Rust
takes B from row 2. The changed program takes row 1 and merges the
two runs. test_fetch_duplicate_skips checks the actual run triples
and rejects this change. The full gate reruns every private probe and
all 40 targeted changes on 2f0700f0.

## Reproduction notes

The gate has 629 main three-arm tests on 3214567e. These cover 352
compact frames, 138 URL normalizations, 35 requests, 54 continuation
checks, one capacity and retry test, one numeric comparison test and 48
private probes. The diagnostic suite includes five page errors, eight
failure callbacks, seven private probes and two vendored js/value checks.
The seed suite checks 36 main and four diagnostic changes. The audit
stage replays 105 reported inputs and 1,000,000 grammar inputs for each
of four entries. Counts for each integrated test executable are in
evidence.json.

Coverage uses wc -l, counting newline bytes. The brief counted one
additional line per file. The 12 files total 4,063 lines, comprising
2,368 in seven implementation files and 1,695 in five standalone test
files. The gate checks the file set, counts and labels against the Rust
tree and compares the five test files and inline module after staging.
Generated fixtures and evidence stay in the output directory.
