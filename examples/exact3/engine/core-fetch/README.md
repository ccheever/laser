# exact-core-fetch in Laser K

Experimental interface for Exact3 fa6a2bcc. See coverage.csv for what runs.
Run `./check.sh` with the pinned environment. The full comparison uses
LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, K_PIN, EXACT3_PIN,
RUSTUP_TOOLCHAIN and RUST_TREE (default EXACT3_BASE). Set CARGO_TARGET_DIR
to retain artifacts in a chosen directory. Its default is a new temporary
directory. `./check.sh k-only` builds both native libraries and portable
Wasm from the K sources in this checkout, with no Rust tree required.

## Public interface and ownership

The host lends plan rows, UTF-8 metadata, raw reply bytes and held values
for a synchronous call. K controls the projection, its scratch allocations,
work counters, budget, identity decisions and publication. The adapter
materializes published results as Exact3 values, cloning the designated
held allocations. No loan survives a call. On capacity refusal discard the
unpublished prefix and retry with more space. On a trap discard everything.

| Rust | K counterpart | State and release |
|---|---|---|
| FETCHES, FAILURE_RECORDS | fetch_hook, fetch_request, fetch_select, fetch_failure | static callback wiring in Rust, K owns each call |
| with_pages | fetch_hook and fetch_page | callback selected by presence of failure hook |
| listing | fetch_hook and fetch_open_listing | caller retains hook and plan |
| listed | fetch_listing_request, fetch_listed and fetch_landing | K computes places and runs, requests the callback and constructs the landing |
| decode | fetch_select converted | K reader and held references |
| decode_bound, decode_bound_flat | fetch_select spelled | K retains exact numeric text and first mismatch |
| decode_bound_mapped | fetch_select mapped | K owns field paths, slots and overwritten values |
| Counts (bytes, numbers, values, built, copied, converted, link_fields, link_bytes, kind_inspections) | FetchWork and result counters | K accumulates per call, Rust exposes cfg fields |
| MappedFieldFailure (row, slot, expected, actual) | FetchWork diagnostic | K chooses row, slot and kinds |
| PageReply (body, headers, first_url, current_url) | fetch_select inputs and fetch_link | immutable loans |
| DecodedPage, NextRequest (token, url) | fetch_cursor, fetch_link output | K publishes rows before continuation |
| PageFailure (Rows, CursorShape, Link, CrossOriginNext, InvalidRequestUrl) | tagged fetch_select and fetch_link status | K chooses failure and payload |
| decode_bound_paged, decode_bound_paged_spelled | fetch_select with paging, mapped or spelled | K owns joint cursor traversal |
| normalized_request_url | fetch_normalize | K writes a canonical HTTP(S) URL or refuses |

The oracle and adapter are scaffolding and earn no coverage.

## Building and replaying

Run from this directory. Use absolute paths for tools, trees and caches.
Use the pinned Cargo workspace with its dependencies already available, a
native64 host, Clang, wasm-ld, Python 3 and Node. All generated source,
artifacts and scratch workspaces live under CARGO_TARGET_DIR/fetch.
The gate compares regenerated fixtures against the committed answers.
It writes evidence.json under CARGO_TARGET_DIR/fetch after all stages
pass. It leaves the checkout unchanged.
The request, failure and URL files contain direct examples. The selection
index is vectors.jsonl. It records test names, byte counts, counters,
errors, supplemental answers and SHA-256 of the entire framed input and
expected result. The harness regenerates the large frames in packed.bin.

* `python3 oracle/join.py` prints the main K unit without consulting Rust.
  `diagnostic()` in the same file joins the native failure unit.
* `./check.sh` builds both with Lean, runs the stock crate and harvests
  inputs. It compares compact results in optimized native, sanitizer and
  Pilot builds. Native and Wasm replay every selection frame. It checks
  independently mutated call graphs, then runs the untouched fetch and
  engine-origin suites against generated native bindings. It compares
  each suite with a stock control. The generated driver and the Rust
  reference share plan and value types. The driver also compiles a
  separate copy of the adapter with an early-return switch for each
  public decoder and callback. In this build, a trace records successful
  K returns for each entry over 32 iterations. Every enabled switch must
  cause a comparison failure. Numeric results compare by bits including
  signed zeros, except that all NaN signs and payloads compare alike.
  The differential uses a million iterations with seed 0x9e3779b9.
  The driver prints the entry, row, state and failing input on a mismatch.
  After harvest, at most two comparison jobs run concurrently.
* The same stage runs `oracle/regressions.rs`, which replays every input
  the audits reported (AUDIT-RESPONSE.md). It also runs `oracle/grammar.rs`,
  a seeded grammar of URLs, Link headers, request plans with cyclic and
  duplicated shapes, and typed GraphQL replies. It runs 1,000,000 inputs
  per entry against unmodified Rust, compares answers and refusals by
  value, and prints the first differing input. The check asserts that
  the outcome classes of each entry sum to the count.
* Before building, the check requires each vendored base file to equal
  the newest snapshot under `examples/exact3/base/snapshot`, and every
  other vendored file to equal its source in `examples/exact3`. Only
  files the joins use are vendored.
* `./check.sh bench` prints eight alternating pairs as CSV. Arm 0 is
  optimized Rust and arm 1 is optimized K. Each round visits urls.tsv
  500 times. The dash in the second column represents refusal.

## Storage and trust boundary

K takes fixed-width fields and checked slices. A selection starts with
16 descriptor words and packed, trusted plan data. The first two words
give the ends of the word and text inputs. K allocates frames, trie edges,
slots and nodes from the remaining space. Handles are u32 word offsets.
A zero handle means no published value. Text ranges contain UTF-8 bytes.
The adapter checks lengths and cumulative ends against u32 before
packing. It refuses oversized input through the corresponding None,
page error or Failure return. The trace build checks the last valid
offset, the first invalid one and addition overflow without allocating
multi-gigabyte buffers. Production calls borrow typed metadata from Exact3. Raw descriptor arrays
are an internal ABI and must come from the packer. Reply bytes can be
arbitrary. The K reader validates those bytes as it consumes them.

The 24-word result holds work counters at 0–6, refusal at 7, mismatch at
8–11, list maximum and remaining page credit at 12–14, cursor range and
kind at 15–17 and state, allocation ends and comparisons at 18–23. K
refuses malformed input, space exhaustion, aggregate credit, list maximum
and conformance with statuses 1–5. Only status 2 permits a capacity retry.
The adapter sums the first seven counters across attempts. It lends all
scratch and frees it when the synchronous call returns. The native
diagnostic unit owns and drops its own arenas.

URL and Link callers lend separate byte slices for preprocessing, host
normalization and the result. K checks the original authority before
removing whitespace, as Rust's `authority_ok` does. `url.lsrk` follows the
url 2.5.9 parser state by state for special, file and opaque URLs. That
covers backslashes, a scheme without `//`, userinfo, ports, the
drive-letter rule for `..` and the percent-encode sets. K resolves anchor
parameters against the current request with the same parser, compares
origins without userinfo against the first request, and returns
FETCH_NONE (`fetch_link` status 7) when a lent slice is too short. The
adapter doubles the slices and retries. The address codecs
come from the grants snapshot. They are imported without its grant
policy functions.

The Rust bridge interns borrowed allocations by address. Only integer
indices enter K. The same allocation reached along two paths has the
same index. Inline text is compared by bytes, numeric identity by all
64 bits, including the sign of zero. K never returns a pointer. The
listing request returns a resource ID only after selection. The host
invokes the supplied callback once. Retrying fetch_landing after a
capacity refusal reuses its answer.

The host binds Rust const function pointers, encodes plan rows and
materializes the published Values, Failure and HttpRequest. K validates
the plan graph in fetch_plan using the vendored js/value implementation.
fetch_paths attaches mapped fields, fetch_variables builds typed request
records and fetch_hook selects callback behavior. The test-only reader
probes injected Numbers implementations on negative zero. fetch_policy
maps each tag to its scanner flags. The Rust oracle uses an independent
input packer in oracle/input.rs. It has no link to either K library.

## Function trace

Run `python3 -B oracle/hits.py` from this directory. The script builds
both test units from committed K and marks the first call to each local
function in temporary copies of the emitted C. It runs the assertions
and compact frames, checking that every local function was reached.
This measures function entry. It does not measure branch coverage.
The full gate independently traces successful calls through the Rust
bindings and tests each bypass. It also corrupts K's output one entry at
a time (`CORRUPT_ENTRY`): it flips each word and byte the binding returns
and negates a boolean result. The comparison must then fail in that entry,
so an adapter that calls K but discards its answer is refused.

## Mutation replay

Run `oracle/mutate.sh` for every local module, or pass module stems as
arguments. Each copy builds the reachable K for its suite with forced
checks. The C driver compares the committed compact frames or invokes
the generated assertions in oracle/km. The compressed compact frames
are checked against vectors.jsonl before use. Private probes exercise
state and capacity boundaries. The full gate also runs these probes
on all three arms. See mutation-survivors.tsv for equivalent changes.
The separate 40 targeted changes in check.sh require explicit false
results on all three arms. The full mutation script validates the reports
against the source lines and equivalent-change ledger with oracle/record.py.
Reports go to CARGO_TARGET_DIR/fetch/mutation. Run `python3 oracle/record.py`
without arguments to verify the committed reports without writing to them.
`./check.sh` runs that verification too, and records the totals in evidence.json.
An individual module invocation returns the raw kmutate exit status.

## Size accounting

The eleven local implementation files have 2,184 K lines. The adapter
has 1,210 Rust lines. The oracle includes 2,170 other Rust lines, 985
Python lines, 32 C lines and 37 JavaScript lines. The two shell entry
points have 45 lines. The handwritten K harness has 903 lines of private
probes and 123 lines of replay and refusal code. The two compiler
reproducers add 10 lines. Counts exclude vendored files, generated
bindings and generated vector data.
