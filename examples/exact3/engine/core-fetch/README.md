# exact-core-fetch in Laser K

Experimental interface for Exact3 fa6a2bcc. See coverage.csv for what runs.
Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR and RUST_TREE set. Use `./check.sh bench` for paired
optimized URL normalization samples with identical input and output checks.

## Public interface and ownership

The host lends plan rows, UTF-8 metadata, raw reply bytes and held values
for a synchronous call. K controls the projection, its scratch allocations,
work counters, budget, identity decisions and publication. The adapter
materializes published results as Exact3 values, cloning the designated
held allocations. No loan survives a call. On capacity refusal discard the
unpublished prefix and retry with more space. On a trap discard everything.

| Rust | K counterpart | State and release |
|---|---|---|
| FETCHES, FAILURE_RECORDS | fetch_request, fetch_select, fetch_failure | static callback wiring in Rust, K owns each call |
| with_pages | fetch_page with report flag | callback selected by presence of failure hook |
| listing | fetch_listed with reply callback | caller retains hook and plan |
| listed | fetch_listed | K records shared rows, places and remap runs, host supplies asks callback |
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

Run from this directory. The five environment paths above should be absolute.
Use the pinned Cargo workspace with its dependencies already available, a
native64 host, Clang, wasm-ld, Python 3 and Node. All generated source,
artifacts and scratch workspaces live under CARGO_TARGET_DIR/fetch.
The committed vector files and the evidence are refreshed on success.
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
  engine-origin suites against generated native bindings.
* `./check.sh bench` prints eight alternating pairs as CSV. Arm 0 is
  optimized Rust and arm 1 is optimized K. Each round visits urls.tsv
  500 times. The dash in the second column represents refusal.

## Storage and trust boundary

K takes fixed-width fields and checked slices. A selection starts with
16 descriptor words and packed, trusted plan data. The first two words
give the ends of the word and text inputs. K allocates frames, trie edges,
slots and nodes from the remaining space. Handles are u32 word offsets.
A zero handle means no published value. Text ranges contain UTF-8 bytes.
Production calls borrow typed metadata from Exact3. Raw descriptor arrays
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

Rust still expands the dependency's Shape from a Plan, packs metadata and
held values, performs the asks callback, reconstructs Exact3 objects,
binds constant hooks and maps K tags to Rust enums and static strings.
Private Rust tests supply additional Numbers implementations. A test-only
reader probes their behavior on negative zero and selects the corresponding
K policy. The production selector does not invoke that probe. See research.md
for the limits of this boundary and the URL implementation.

## Size accounting

The ten local implementation files contain 1,692 K lines. Unchanged
dependency copies under vendor are excluded. The Rust adapter has 1,040
lines. Other scaffolding includes 670 Rust lines, 477 Python lines,
107 K test lines, 37 JavaScript lines and 7 shell lines. Vector data and
generated compiler bindings are excluded from these counts.
