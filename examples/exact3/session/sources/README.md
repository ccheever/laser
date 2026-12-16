# Authored sources and provenance

The frozen descriptors are in ../types.lsrk. See the [lead interface](../README.md)
for the complete public surface. Rows below describe the intended ownership.
Only the [coverage table](coverage.csv) records credit.

| Rust | K | Owner |
|---|---|---|
| Shift::range and new | ses_shift_range, ses_shift_new | Edit owns the range and revision pair. Offsets count bytes. |
| Shift::apply and revert | ses_sources_move, ses_shift_apply | A selection owns its place, direct caller and outer callers. A failed movement retains the already advanced prefix. |
| Shift::with_graph, advance_graph, with_held and held | ses_sources_capture, ses_sources_attach, ses_sources_advance, ses_sources_hold and SesShiftCapture.row.held | Edit retains the optional graph and identity projections. |
| design_path | Contract provider still required | Rust asks Contract for the selected design. |
| Sources::read, read_contracts | ses_sources_open, ses_sources_read, ses_sources_include | Compiler lends the reached graph. K filters builtins and pins before host reads. |
| Sources::name_at, text, file_revision, root, app_design, contracts | ses_sources_find, ses_sources_file, ses_sources_contract, ses_sources_path_rank | Snapshot owns an ordered index and validated text spans. |
| Sources::accept, revision, contract_revision, publication_contract_revision | ses_sources_store, ses_sources_seal, ses_sources_redirect, ses_sources_publish | Writer publishes new graph digests only after a successful update. The Contract provider supplies SHA-256 framing and the label. |
| Sources::local_imports | ses_sources_imports | K orders and deduplicates typed rows, selects byte ranges and rejects invalid text. Rust converts the output to the required BTreeMap. |
| Sources::public_error | Contract provider still required | Rust relabels compiler errors. |
| Sources::check_files_except, verify | ses_sources_check, ses_sources_verify | K chooses files, checks bytes and writes diagnostics. |
| Sources::identity, mounted_identity, caller, resolve, test_ids | ses_sources_resolve, ses_sources_anchor, ses_sources_unique, ses_sources_mounted, ses_sources_file | Selection owns its caller evidence. Syntax provider owns parsed extents. |
| Sources::slice | ses_sources_slice | Snapshot lends only ranges on UTF-8 boundaries. |
| Provenance for CoreEngine | ses_sources_begin, ses_sources_query, ses_sources_result | One SesReader per engine borrow. A pending query owns a serial until the matching completion. |
| detail, declared, place | ses_detail, ses_sources_position, methods 1–3 | Engine retains the turn and declaration objects. K formats public positions. |
| mounted, mounted_at, enclosing_callers | methods 4–6, ses_provenance_request, ses_sources_caller | Caller owns site and position inputs. Engine loans are valid until the projection returns. K admits the column and validates the whole path chain. |
| DevelopmentLocations, development_locations | SesLocations, method 7 | Development and optional component handles belong to the same snapshot. |
| plain_mounts, scene, selection_scene | methods 8–10 | The engine lends ordered scene results with their keys and parents. |
| located, excluded | methods 11–12, ses_sources_position | K distinguishes mutable location access from observation. The engine retains the cache and exclusions. |

## Build and evidence

Run `./check.sh` from this directory. The script uses the parent
environment, the pinned Rust tree and scratch Cargo target. It builds
the optimized native library and Wasm, checks Lean, compares the
original Rust outputs with the frozen vectors, runs the generated
comparison, exercises the adapters and replays the cases in all three
Laser arms and under Node. It then builds the CLI and runs the unfiltered
session and host-engine tests twice in a disposable tree. The two
runs must agree on test totals, exit status and failing names. The
`rung3.passed` field requires both packages to pass. See
[evidence.json](evidence.json) for the actual results.

| Command | Scope |
|---|---|
| `./check.sh replay` | K and frozen observations without the Rust checkout |
| `./check.sh portable` | Differential, seeded faults and sweep hash verification |
| `./check.sh integrate` | Stock and linked packages plus per-test K style call witnesses |
| `./check.sh sweep` | Sweep changed owners with a fast Wasm test followed by the frozen vectors |
| `./check.sh bench` | Eleven paired Shift::range timings and process memory in bench.json |

The 837 lines of local implementation K exclude dependencies. The
oracle has 2,547 lines of Rust, Python and K including its replay.
The adapter has another 934 lines, including its installer. There are
663 lines of borrowed style adapter Rust. None count toward coverage.
The linked style fixtures exercise the separate exact-style library.
The host supplies live engine data and file I/O. See
[research.md](research.md) for the remaining Rust behavior and limits.

The unchanged base order and renderer are in oracle/base.order and
oracle/frozen.py. Their content, the recorded compiler and the entire
replay dependency set must match the initial mutation report. The 59
manual faults were run at the pre-edit baseline. Each extension has
its own test module, file hashes and kmutate results. The default check
verifies the records, then runs the full package comparison.

## Storage and calls

A snapshot starts with two zero words and a byte loan. Each live row
holds the name and contents as two offset-length pairs, then text and
contract flags and a 16-byte revision offset. A short loan returns -1
before publication. Grow the short loan and retry with the old prefixes.
The writer invalidates row positions on insertion. Readers never retain
a row position after returning. Only a read completion can replace a
pending file check. K keeps raw path bytes in a parallel ranked index. The Rust shim
converts each checked byte range to a borrowed Path at the boundary.
It loans text, public names and per-file revisions back from the indexed bytes.
Replacement reclaims its old segment before appending, after checking
the replacement fits. The graph reader visits app.contract first,
then the remaining contracts by public name.

For a reached file the path adapter supplies ancestor membership,
relative path bytes and the result of reading a requested package.json.
ses_sources_parent chooses the stopping point. ses_sources_manifest
accepts a string in the last top-level name field of a complete JSON
value. ses_sources_name formats the relative path with forward slashes.
Keep the manifest scratch at least as large as the input and discard
its contents if the result is negative.

The shift loan has seven words per place. The first four select the
file and revision, the next two are the byte range, and the last marks
publication. A stale place stops the pass and retains earlier changes.
A caller slice is invalidated on movement. The contract parser still
provides use and attribute spans. K checks the occurrence count and
the saved offset, refuses duplicate anchors and selects byte ranges
from the declared line and column. The engine retains the scene.


The mounted-identity check takes presence flags separately from use
ordinals. Zero is a valid ordinal. It checks row keys first, then
the declaration, agreement of the two use slots, the caller file
and finally the caller source. A successful response permits the
Rust projection to assemble the typed identity. The builtin file
slot is -1, a missing source is zero and live graph slots are positive.

## Calls for other groups

Use the public declarations in shift.lsrk, graph.lsrk, readers.lsrk,
anchors.lsrk, names.lsrk, paths.lsrk, catalog.lsrk and chain.lsrk. Keep the loans alive through a synchronous
call. Retain the publication revision across a host request. A second
edit requires a new lookup before applying its result.

| Entry | Result and action |
|---|---|
| ses_sources_read | Zero skips the row. One takes an overlay. Two requests host bytes. |
| ses_sources_store | One updates the graph and path index together. Grow rows on -1, content on -2 or path bytes on -3. A conflicting path returns -4. Invalid metadata returns -5. |
| ses_sources_imports | Supply one SesSrcImport per graph row. Consume only the returned prefix. Retry on -1, or read the diagnostic of length -result on any lower value. |
| ses_sources_accept | A positive result is the new row offset. Grow on -1 and reject invalid name bytes on -2. An invalid file body still has a revision. |
| ses_sources_path_add | Use zero-based (offset - 2) / 7 from ses_sources_accept and whether the name already existed. K shifts the ranges and retains the path bytes. A short loan leaves the index unchanged. |
| ses_sources_path_rank | Compare the stored path components, returning a one-based rank or zero on absence. Keep these rows with the same graph as the text. |
| ses_sources_find, ses_sources_entry | The lookup returns zero for no row. Entry returns byte count, -1 for a short output or -2 for missing or non-text content. |
| ses_sources_revision | Pass a 16-byte output. Select the contract-only or complete graph with the only flag. |
| ses_sources_contract | Begin at zero and pass each returned row back as cursor until the result is zero. |
| ses_sources_check | Pass completed=false first. Read only on -1. Return the bytes or the I/O message with completed=true. Zero succeeds, a positive length selects the diagnostic, -2 signals an inconsistent row and -3 a short output. |
| ses_sources_resolve | Codes 1 and 5 request a unique use or literal lookup. Resume with 1 for no match or 2 for a unique match. Codes 2, 3 and 7 refuse a changed use, an absent use identity or a stale declaration. Codes 4 and 6 keep or replace the declaration. |
| ses_shift_apply | Zero commits the entire edit. A positive one-based row is stale. Commit only the earlier flagged rows. A malformed loan returns -1 before movement. |

## Shared captures

The root and both revision strings share a metadata loan. ses_sources_open
stores raw Unix bytes after two 16-byte digest slots. ses_sources_seal
computes both digests before publishing either. A selected design is a
one-based rank in public name order. On insertion supply the inserted
one-based rank, or zero on replacement. ses_sources_redirect resolves
edits through app.forma. Reborrow names after every store.

ses_sources_capture constructs a SesShiftCapture in a private K arena.
Keep the returned record and byte loan together. ses_sources_attach
interns graph labels together and retains an offset and length for the
first. ses_sources_hold binds the optional host identity reference.
Apply and revert both use ses_sources_move. Discarding a shift drops
its backing storage and identity loan. The adapter retains the Rust
Identity payload because held() returns a typed reference to it.

ses_sources_reader initializes a SesReader against a single engine
borrow. The adapter scopes one engine and snapshot to each synchronous
call. K callers can reuse the reader across calls on the same snapshot.
Submit the method number in trait order starting at one. Method 5
requires a present column and method 11 asks for a mutable location
lookup. Return the issued serial and bound snapshot to ses_sources_result.
A negative result rejects a stale completion. Zero means absent and a
positive reference may point to an empty list. CoreEngine supplies the
objects, and the adapter projects the borrowed Rust values and clones
turn detail. K formats the three public location strings using base_digits.

For ses_shift_range, a two-word output rejects arithmetic overflow.
A three-word output also carries the wrapped values and the first fault
code. Zero means no fault, one means subtraction overflow and two means
addition overflow. The caller implements Rust's overflow policy using
the indicated arithmetic operation. The check compares both policies
independently of debug assertions.

For a single synchronous call use ses_sources_begin. It opens the
reader, checks the column and issues the request together. An invalid
request leaves the output untouched. Complete even an absent result.
For enclosing callers, pass each borrowed path and its two offsets to
ses_sources_caller in engine order. The local SesSrcFrame rows retain
the raw path range and both coordinates. Grow the rows on -1 and the
bytes on -2. An invalid path returns zero and clears both cursors.
Only consume the prefix after the last successful append. An empty
present sequence yields an empty vector.
