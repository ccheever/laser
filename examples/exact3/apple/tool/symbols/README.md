# Apple link-map ledger

The symbols group owns the three paths in coverage.csv. This is the interface
for publication and measurement in the joined tool. Each synchronous K call
borrows its inputs, builds private scratch, publishes one result and drops all
temporary storage. The caller owns the returned bytes. Indices and lengths
are u32 and charges are u64.

| Rust item | K counterpart and ownership |
| --- | --- |
| Ledger, UNOWNED, BUILD_PATHS | AtLedger and AtLedgerEntry projection of sorted names and byte counts. K owns the names, including the two fixed group labels. |
| rust_crate | at_ledger_rust_crate returns a borrowed span in the original symbol. |
| of_link_map, group | at_ledger_of_link_map and at_symbols_group own section state, object index, classification, totals and first error. |
| of_bundle, resources | at_ledger_bundle owns the map and resource walk. Host lends file bytes, directory entries and metadata. |
| FORBIDDEN, SENTINELS | at_symbols_rules and at_symbols_sentinels own ordered static strings. |
| Held (group, name, owned, inlined, named) | AtSymbolsHeld counters keyed by K rule ordinal, ordered by group and name. |
| Forbidden (objects, crates, sentinels, unread), forbidden | at_ledger_forbidden owns ordered object reports, held rows, reached counters and the first unread symbol with totals. |
| Forbidden::findings, copied_engine_findings, named_only, table | at_ledger_render owns filtering, ordering, totals, padding and text. |
| v0::Named (defined, over, types, instantiated), read | at_symbols_read owns the grammar stack, cursor, references and ordered role spans borrowed from the symbol. |
| executable_bytes, components, check | at_ledger_executable_bytes, at_ledger_components and at_ledger_check own aggregation, ceiling comparison and ordered diagnostics. |
| live_symbols | at_ledger_live_symbols owns strict parsing and returns borrowed byte spans or the first error. |
| product_link_map | at_ledger_product_link_map owns path selection and diagnostics. The host reads the requested file. |

Run ./check.sh with the port environment and RUST_TREE set. Run ./check.sh
bench for paired optimized timings of crate-root extraction on the same corpus.
Compare elapsed ns for complete passes, including the borrowed result check.
Record process peak RSS and keep the Rust implementation regardless of timing.

## Calling K

Use the file list in [order](order) under the lead's join rules. The two
base 006 files in vendor/base are byte-identical to the published snapshot.
The check copies types.lsrk unchanged next to the scratch build and imports
AtSpan and AtLedgerEntry. No generated Rust or original Rust source is
needed to run `./check.sh build`.

All multibyte integers in the exchange buffers are little endian. A string
is a u32 byte length and that many bytes. A ledger is a sequence of
string and u64 pairs in strictly increasing Rust BTreeMap key order. K
rejects duplicates, reversed keys, invalid UTF-8 and truncated records
even for recorded limits that no measured group uses. The projection is the
contents of the AtLedger entries list. AtLedgerEntry.name resolves to the
job-local byte offset and the row carries the length. For textual fields
the bytes are UTF-8. Raw symbols and OS paths can contain any bytes.

The final argument of each writer is an exclusive initialized byte slice.
A nonnegative i64 publishes that many bytes. A negative length asks for
the exact required capacity without changing the destination. The separate
value −4294967296 refuses an invalid frame or unavailable storage. A trap
discards the private result with unknown charge. The Rust adapter converts
the returned bytes to the original ownership types.

| Entry | Input and result |
| --- | --- |
| at_ledger_rust_crate | UTF-8 symbol. Returns u64 with offset in the high word and length in the low word, or zero for absent. |
| at_ledger_v0 | UTF-8 symbol. Outputs records of a role byte (0 defined, 1 over, 2 types, 3 instantiated) and a string. Empty output means unreadable. |
| at_ledger_group | A string symbol followed by the object text. Returns raw group text. |
| at_ledger_of_link_map | Raw link map and executable u64. Returns status byte 0 and a ledger, or 1 and raw diagnostic text. |
| at_ledger_live_symbols | Raw map. Status 0 precedes u32 offset and length pairs into that map. Status 1 precedes the diagnostic. |
| at_ledger_components, at_ledger_executable_bytes | Ledger bytes. Return a sorted ledger or one u64 respectively. |
| at_ledger_check | App string, measured ledger as a length-prefixed block, remaining recorded ledger bytes. Two scalar u64 totals follow the input slice. Returns a sequence of failure strings. |
| at_ledger_forbidden | Raw map. Emits tagged records in order. Tag 1 or 3 carries one object or sentinel string. Tag 2 carries group and crate strings then owned, inlined and named u64 counts. Tag 4 carries two u64 counts and the first unread name string. |
| at_ledger_render | Tagged report and u32 mode. Modes 0, 1 and 2 return strings for findings, scoped findings and named-only messages. Mode 3 returns the raw table. |
| at_ledger_constants | Selectors 0 through 3 return UNOWNED, BUILD_PATHS, FORBIDDEN and SENTINELS. The last two use one group and key per line. Only these constants are materialized at adapter build time. |
| at_ledger_bundle | Map path string, bundle path string, remaining executable path bytes. Returns a ledger or failure like at_ledger_of_link_map, or a pending request. |
| at_ledger_product_link_map | Bundle path bytes. Returns status 0 and raw file contents, status 1 and a diagnostic, or a pending request. |

The two filesystem jobs also take a completion byte log and a u64 job
generation. Start with an empty log. Status 2 carries eight u64 AtRequest
cells in declaration order followed by the path. Op 8 reads, 4 requests
metadata (flag 1 asks whether it is a directory), 2 opens a directory,
12 advances its iterator and 3 releases it. Append eight AtCompletion
cells followed by the returned data. The data offset is relative to the
start of the entire log. A failed request supplies errno and its OS text.
Use the same job inputs for the next call. K checks generation, sequence,
op, handle and data window before consuming a completion. Only run the
next requested primitive. Retrying for capacity reuses the same log.
Dropping a job releases the host's remaining iterator slots. No persistent
K state or mutable process-wide table survives a call.

## Evidence and reproduction

Use the pinned environment with Cargo, rustc, Node, Python 3, K and Lean.
The default check takes RUST_TREE from the environment or the lane copy.
The harness uses scratch workspaces under CARGO_TARGET_DIR. Its source
tree, captured vectors and K modules can be audited separately.

On macOS the native test linker cannot read the arm64e.x1 architecture
in SDK 27 stubs. The replay uses the lead's AT_SDKROOT when set. Otherwise
it looks for a locally installed SDK 26 in the Command Line Tools receipt.
The choice applies only to the native replay and is recorded in evidence.
The regular toolchain SDK still applies to the Rust test workspace.

| Command | Scope |
| --- | --- |
| `./check.sh` | Regenerate Rust answers in scratch, compare committed vectors and the Unicode table, run native and Wasm replays, generated differential cases, adapter bypasses and directed mutations. Write evidence.json with matching separate audit summaries labeled by ran_in_invocation. |
| `./check.sh replay` | Replay committed vectors in the three test arms without the Rust tree. |
| `./check.sh mutate` | Run kmutate per production file, check each survivor against mutation-survivors.tsv and write mutations.json. |
| `./check.sh join` | Assemble the current groups in lead order, normalize indentation only in scratch and verify the library with Lean. |
| `./check.sh integrate` | Run the wider library baseline, install the adapter only in scratch, rerun the ledger, four integration targets and the library, then run a real dependent. Writes integration.json and propagates failures. |
| `./check.sh all` | Run the default, joined, automatic mutation and integration checks together. The known Swift ceiling failure yields a nonzero exit. |
| `./check.sh bench` | Time seven alternating process pairs for the 54-name corpus and record wall time and peak process RSS in bench.json. |

The Rust vector build uses Cargo package overrides for exact-apple-tool
to select optimization level 3 and release overflow semantics. The
workspace and integration tests retain their original profiles. The
reference gives wrapping u64 totals when charging linked bytes, grouping
Swift rows and accumulating report columns. Each such addition has its
own directed mutation. Public table inputs also include multibyte names
whose scalar count differs from their UTF-8 length.

The generated comparison counts each successful match separately and
requires at least a million for every listed operation. This includes
the initial product path request and the two filesystem jobs driven to
completion against real files. The seeded path cases mix readable and
missing paths, non-UTF-8 names, rejected paths, redundant separators,
dot components, a malformed map and a nested resource. The Rust answers
include complete diagnostics. All operations use bytes or integers.

The independent Rust harness links Cargo's unmodified library for public
calls. Its test module includes ledger_tests.rs unchanged. Rust's private
v0 reader is copied unchanged to the harness. The generated comparison
and benchmark also compile the original ledger sources with optimization.
The adapter replaces ledger.rs only in a disposable workspace, leaving
ledger_tests.rs intact and removing the Rust v0 call path.

Counted separately from the port, oracle/ contains 1,147 Rust lines, 501
Python lines, 14 shell lines, 11 JavaScript lines and 222 K test lines
outside adapter/. The adapter has 291 Rust lines plus 34 lines for
constant emission and linking and 61 lines of integration probes.
Compiler bindings are scratch output. No scaffolding is credited in
coverage.csv. See [research.md](research.md) for limitations.
