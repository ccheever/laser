# Stable K exports in shared/

A published record keeps its name and field layout. A change is a new
record. Functions keep their names, parameters and results. Import each
record from the module that defines it, and LoSpan from types.lsrk.
Check both targets with `bash shared/check.sh`.

## shared/unit_catalog.lsrk

Published 2026-12-15 under compiler 335a4d45 for the unit catalog seam.

| Name | Kind | Contract |
|---|---|---|
| LoCatalogUnit | record | One unit row: 17 LoSpan fields (id, source, check, prepare, build_prepare, tool_build, publishes, builds, package, awaited_reason, awaited_until, awaited_diagnostic, exclusive, prebuilt, paths, requires, readings), 7 u64 options (hourly_seconds bits, budget_ms, linux_budget_ms, measured_ms, max_format_files, simulator_slots, unavailable_exit bits), then present, flags, gate and platform as u32. Bits and tags are documented in the file. |
| LoCatalogPackage | record | name, directory, dependencies (label rows of names), member. Rows are in strictly increasing name order. |
| LoCatalogCopy | record | file, at, check, package, prepare of one table in a copied file. |
| lo_catalog_size(units, packages, copies, labels, numbers: u32) -> u64 | fn | Words in the host projection. |
| lo_catalog_load(w, text, edit units, edit packages, edit copies, edit labels, edit numbers) -> u64 | create | Validates the whole projection, then clears and fills the five arenas. Returns 0, or one plus the first refused word. A refused projection leaves the arenas unchanged. When an arena refuses a row, the arenas hold the rows stored before it. At most 65535 units, packages and copies and 1048575 labels and numbers (changed from 16777215 on 2026-12-16, before any consumer outside units). |
| lo_catalog_store(units, packages, copies, labels, numbers, edit w) -> u64 | fn | Writes the projection back. A short loan returns the size and writes nothing. |
| lo_catalog_unit_add(edit units, u) -> u32 | create | Appends a row and returns its index, or 0xffffffff. |
| lo_catalog_find(units, text, id) -> u32 | find | First row with this id, or 0xffffffff. |
| lo_catalog_package(packages, text, name) -> u32 | find | Binary search by name, or 0xffffffff. |
| lo_catalog_set_gate / lo_catalog_set_platform / lo_catalog_set_flags(edit units, index, value) -> bool | edit | `requires` an index in range and a valid tag or flag set. A refused precondition stops the call before any edit: a native test traps with a contract violation, and a wasm32 export returns status 4 without writing its result. Check the index and value first when a refusal is an expected outcome. |
| lo_catalog_gate, lo_catalog_price, lo_catalog_hourly_host(u) | query | Unit::gate, Unit::price, Unit::hourly_host. |
| lo_catalog_command_compare(text, a, b) -> u32 | query | Unit::command order: preparation then check, absent first; 0 less, 1 equal, 2 greater. |
| lo_catalog_compare, lo_catalog_equal, lo_catalog_span, lo_catalog_word, lo_catalog_absent, lo_catalog_is_absent | helpers | Span comparison and the one-word span form (start in the high half, all ones absent). |

The host projection is five count words (units, packages, copies,
labels, numbers), then 28 words per unit, 4 per package, 5 per copy, one
per label and one per number. Each span is one word. The host keeps the
words between invocations. Only K writes them: through lo_catalog_store,
or through a converter that the check compares field by field.

Host entries in shared/unit_catalog_test.lsrk exercise the module on
both targets: lo_catalog_roundtrip, lo_catalog_apply (find, package,
three edits) and lo_catalog_query. The Wasm replay also loads a catalog
at each count limit and one past it.

Adopted by units/report.lsrk, which loads the catalog for the budget
report (see LEAD-NOTES.md).

## shared/unit_controls.lsrk

Published 2026-12-16 under compiler 335a4d45 for the named timing
controls seam: the `BTreeMap<String, Vec<bool>>` that
`receipt::Inputs::changed_readers` builds and `Units::select` reads.

| Name | Kind | Contract |
|---|---|---|
| LoControlRow | record | path (LoSpan into the text) and hits (LoSpan into the hit arena, one byte per catalog unit, 1 when that unit's reading of the file changed). Rows are in strictly increasing path byte order. |
| lo_controls_size(rows, units: u32) -> u64 | fn | Words in the host projection. |
| lo_controls_load(w, text, edit rows, edit hits) -> u64 | create | Validates the projection, then clears and fills both arenas. Returns 0, or one plus the first refused word. A refused projection leaves the arenas unchanged. When an arena refuses a row, the arenas hold the rows stored before it. At most 65535 rows and 65535 units. |
| lo_controls_store(rows, hits, units, edit w) -> u64 | fn | Writes the projection back. A short loan returns the size and writes nothing. |
| lo_controls_add(edit rows, edit hits, text, path, flags) -> u32 | create | Appends a row after every existing path; nonzero flags store 1. Returns the index, or 0xffffffff when the path is out of order or outside the text, the flag count differs from the first row, or storage fails. |
| lo_controls_find(rows, text, path) -> u32 | find | Binary search by path bytes, or 0xffffffff. |
| lo_controls_hit(rows, hits, row, unit) -> u32 | query | 0 or 1, or 0xffffffff for a unit outside the row. `requires row<rows.len`. |
| lo_controls_set(rows, edit hits, row, unit, value) -> bool | edit | Sets or clears one hit; false for a unit outside the row. `requires row<rows.len`. |
| lo_controls_all(rows, hits, row) -> bool | query | Every hit of the row is set. `requires row<rows.len`. |
| lo_controls_widens(rows, hits, text, path) -> bool | query | Units::select on one control file: true without a row; with a row, true only for Cargo.lock with every hit set. `controls: None` behaves as a map with zero rows. |
| lo_controls_selected(rows, hits, text, path, unit) -> u32 | query | Units::select for one changed path and unit: 0 no row (Rust asks Units::reads), 1 changed, 2 unchanged, 3 unit outside the row. |

The host projection is two count words (rows, units), one path span per
row, then ceil(units/64) bit words per row: bit i of word i/64 is unit i,
and padding bits are zero. A refused precondition behaves as in the
catalog: a native test traps, a wasm32 export returns status 4.

Host entries in shared/unit_controls_test.lsrk exercise the module on
both targets: lo_controls_roundtrip and lo_controls_apply (find, hit,
set, all, widens, selected, add).


## shared/unit_load.lsrk

Published 2026-12-16 under compiler 3214567e for the unit table load
seam: the directory listing, kind checks and name rule that
`units::toml_files` and `read_declarations` run around a stat and a
read. No record; every value is a word, a span or a byte.

| Name | Kind | Contract |
|---|---|---|
| lo_load_check(w, text) -> u64 | fn | Validates a listing projection: a count of at most 0xfffff, then one path span per path, strictly increasing as bytes. Returns 0, or one plus the first refused word. |
| lo_load_entries(w, text, dir, edit list) -> u64 | fn | The first component under `dir/` of every listed path, once each, then `dir` itself when listed, in byte order (Rust's BTreeSet, so `dir/a` sorts before `dir/a.toml`). Writes spans into text and returns the count, or 1<<63 plus the refused listing word. A short list returns a length that suffices, at least the count, and writes nothing; retry with it. |
| lo_load_keep(entries, text, dir, kinds, edit keep) -> u64 | fn | Kinds per entry: 0 missing, 1 regular file, 2 directory, 3 other (a link). Writes the indices of the kept `.toml` files and returns their count, or 1<<63 \| code<<32 \| index of the first refused entry: code 1 the declaration root is not a directory, code 2 an entry must be a regular file (a `.toml` entry, or under loop/tables/units any directory), code 3 an entry span outside the text. `requires kinds.len==entries.len and keep.len>=entries.len`. |
| lo_load_unit(path) -> u64 | fn | file_unit plus the name rule: the span of NAME in `loop/tables/units/NAME.toml` when NAME matches `[a-z][a-z0-9]*(-[a-z0-9]+)*` and is not `all`, else 0xffffffff. |
| lo_load_message(code, file, edit dst) -> u32 | fn | Writes `FILE: MESSAGE` for codes 1 to 4 (4 is `disappeared`) and returns its length, or the length alone, writing nothing, when dst is short. Another code or a file over 0xffff bytes returns 0xffffffff. |

Host entries in shared/unit_load_test.lsrk (lo_load_entries_abi,
lo_load_keep_abi, lo_load_unit_abi, lo_load_message_abi) exercise the
module on both targets.

## shared/unit_owner.lsrk

Published 2026-12-16 under compiler 3214567e for the owner map seam:
`Units::owner_by_directory` and `Units::owner`. No record. The map
projection is two span words per local package in name order over one
text, its directory then its name. The table is u32 slots, each zero or
one plus a package position.

| Name | Kind | Contract |
|---|---|---|
| lo_owner_build(pairs, text, edit slots) -> u64 | fn | Fills slots from the projection and returns the slot count the table needs, 2*packages+1. A shorter slots is left untouched; retry with the returned count. A longer one works. When packages share a directory the last in name order owns it, as the HashMap collect keeps the last insert. Refuses with 1<<63 for an odd or oversized word count and 1<<63 \| i+1 for a word i outside text, writing nothing. |
| lo_owner_find(path, pairs, text, slots) -> u64 | fn | The package whose directory most closely contains path: path itself, then each prefix before a slash from the longest, then the root "". The high half counts the directories tested (Units::owner's path_checks); the low half is one plus the owner's position, or 0. Read the owner's name from pairs[2*position+1]. All ones when slots is not a table lo_owner_build wrote over these pairs and text, or the path is longer than 0xfffffffd bytes. |

Host entries in shared/unit_owner_test.lsrk (lo_owner_build_abi,
lo_owner_find_abi) exercise the module on both targets.

## shared/process_output.lsrk

Published 2026-12-16 under compiler 3214567e for the process output
seam: `process::Output`, the result `run_until` builds after wait,
`command_output`'s budget stop, the total that hourly artifacts
`execute` folds, and the failure message of `Unit::missing_requirements`.
It uses the frozen LoOutput record of types.lsrk unchanged.

A table is host-held: six words per row, LoOutput's fields in order
(success, timed_out, code, log, elapsed_ms, cpu_ms), and log span words
(start<<32|count) over one UTF-8 byte store. A row's log is the index of
its span. code is the exit code, or 0xffffffff for none (timed out, a
signal, a budget stop). Rust's Some(-1) has no row.

| Name | Kind | Contract |
|---|---|---|
| lo_output_none() -> u32 | const | 0xffffffff, the code of a result without one. |
| lo_output_finish(timed_out, status, log, elapsed_ms, cpu_ms) -> LoOutput | create | The result after a run: success only when it did not time out and status is 0; a timed-out run keeps no code. status is the exit code, or 0xffffffff for a signal. |
| lo_output_budget(error) -> bool | query | command_output: the error text starts with `budget-exceeded`. |
| lo_output_stopped(log) -> LoOutput | create | command_output's result for a budget stop: timed out, no code, no time; its log is the error. |
| lo_output_get(w, row) -> LoOutput, lo_output_put(o, edit w, row) -> u32 | fn | Read and write row row of the words; put returns row+1. `requires 6*row+6<=w.len`. Read only a checked table. |
| lo_output_check(w, logs, bytes) -> u64 | fn | 0, or one plus the first refused word, counting the row words and then the log spans. A word count that is not a multiple of six refuses word 0. Flags are 0 or 1, code and log fit u32, log names a span, every span lies in bytes and is UTF-8. |
| lo_output_trim(s) -> u64 | query | str::trim: the span left after dropping Unicode White_Space (char::is_whitespace) at both ends. s must be UTF-8. |
| lo_output_tail(s, limit) -> u32 | query | process::tail: the start byte of the last limit scalars. |
| lo_output_failure(w, logs, bytes, row, limit) -> u64 | query | tail(output.log.trim(), limit) for a failed row, as a span of bytes; all ones for a row that succeeded; 0xfffffffffffffffe for a row or log lo_output_check refuses. `requires 6*row+6<=w.len`. |
| lo_output_missing(commands, text, w, logs, bytes, limit, edit message) -> u64 | fn | Unit::missing_requirements: row i is the output of command i (a span word over text). Writes "missing requirements: " and, for each failed row in order joined by ", ", the command, ": " and its failure text. Returns the byte count, or 0 with nothing written when every row succeeded. A shorter message is left untouched; retry with the count. Refuses, writing nothing, with 1<<63 for a row count that differs from the command count, 1<<63 \| 1<<62 \| i+1 for command i outside text or not UTF-8, and 1<<63 \| n for a table lo_output_check refuses with n. |
| lo_output_fold(edit w, total, part, timed) -> u32 | edit | The artifacts total: success needs both; a failed part's code replaces the total's. With timed, the times add and a timed-out part times out the total (each test executable); without, only success and code fold (the documentation run). The caller appends the part's header and log to the total's log. 1 when the total is timed out and the caller stops, 0 to continue, 2 with no edit for a flag above 1, a code or total log past u32 or a time past u64 (where a Rust test build panics). `requires` both rows in w. |

Host entries in shared/process_output_test.lsrk exercise the module on
both targets. Adopted by units/output.lsrk for Unit::missing_requirements
(see LEAD-NOTES.md).

## shared/tree_digest.lsrk

Published 2026-12-16 under compiler 3214567e for the artifact keys
seam: `tree::digest` and `tree::content_key`, the SHA-256 digests that
artifact keys, input fingerprints, workspace directories and receipt
digests are made of. No record. It imports `base_sha256` from the
vendored process/vendor/base/digest.lsrk (snapshot 007, unchanged);
copy that file beside it.

| Name | Kind | Contract |
|---|---|---|
| lo_digest_size(parts) -> u64 | fn | The message size of tree::digest: eight bytes plus the bytes of each part. |
| lo_digest(parts, text, edit scratch, edit hex) -> u64 | fn | tree::digest over span words of text: SHA-256 of each part's length (u64 little endian) and bytes, written as 64 lower-case hex digits into hex. Returns the message size; a shorter scratch leaves hex untouched, retry with the size. Refuses, writing nothing, with 1<<63 \| i+1 for part i outside text and 1<<63 for a message past 4 GiB. `requires hex.len>=64`. |
| lo_content_key(identity, names, prints, text, edit scratch, edit hex) -> u64 | fn | tree::content_key: SHA-256 of the identity span and then, for each name in order, its fingerprint span, or for an absent input (print word all ones) the 64 hex digits of digest(["absent", name]). Returns the scratch size it needs (the key's message and room for the longest absent name's message); a shorter scratch leaves hex untouched. Refuses, writing nothing, with 1<<63 for a name and print count that differ or a size past 4 GiB, and 1<<63 \| i+1 for a span outside text, counting the identity as 0, names from 1 and prints after them. `requires hex.len>=64`. |

Host entries in shared/tree_digest_test.lsrk exercise the module on
both targets; the replay compares node's own SHA-256.

## shared/hourly_workers.lsrk

`hourly::worker_settings` (loop/src/hourly.rs) with `deadlines::setting`
and `hourly::worker_count`. Stable since 2026-12-16.

* `lo_workers(kinds: Slice[u32], values: Slice[u64], text: Slice[u8],
  edit counts: Slice[u64], edit message: Slice[u8]) -> u64`. Four slots:
  EXACT_HOURLY_WORKERS, EXACT_HOURLY_TEST_THREADS, RUST_TEST_THREADS,
  then the processor query. `kinds[i]` is 0 absent (slot 3: not asked
  yet), 1 a value (`values[i]` spans the bytes in text; slot 3 holds the
  count) or 2 an error (`values[i]` spans the host's text of the VarError
  or io::Error). The result is one of:
  * 0, with `counts[0]` workers and `counts[1]` test threads;
  * 1 (ASK): query `available_parallelism`, fill slot 3, call again;
  * 2: refused input (a kind above 2, a span outside text, a zero
    count);
  * `TOP|n`: an n-byte refusal written to message;
  * `TOP|LONG|n` (`LONG` = 1<<62): message too short, nothing written.

  Requires 4 kinds, 4 values and 2 counts. Only a 0 result writes
  counts.
* `lo_workers_parse(s: Slice[u8]) -> u64`: `usize::from_str` (64-bit)
  and the positive filter. 0 means "{name} needs a positive integer".

## shared/shell_steps.lsrk

shlex 2.0.1 (`shlex::split`, `shlex::Shlex`) and `evidence::steps`
(loop/src/hourly/artifacts/evidence.rs). Stable since 2026-12-16. Words
are spans (`start<<32|count`) into the text the call writes; each call
first copies the line to `text[0..line.len]`.

* `lo_shlex_split(line: Slice[u8], edit text: Slice[u8], edit words:
  Slice[u64]) -> u64`: the word count n, each word written after the
  line and its span to `words`. On a refused line (an open quote or a
  final backslash) it returns `TOP|n`, with the n words `shlex::Shlex`
  yields before it stops already written. `shlex::split` is `None` on
  TOP; iterating `Shlex::new` (units.rs) reads the n words either way.
  Returns `TOP|LONG` when a buffer is short. `text.len >= 2*line.len`
  and `words.len >= line.len/2+1` always suffice.
* `lo_steps(line: Slice[u8], edit text: Slice[u8], edit list:
  Slice[u64], edit work: Slice[u64]) -> u64`: the step count (at least
  1), with the step list in `list`. Returns `TOP` where Rust returns
  `None`, and `TOP|LONG` when text, list or work is short: grow the one
  you can and call again. One record per step, in Rust's order:
  * a header `joined|assignments<<8|words<<32`, where joined is 0 for
    none, 1 `&&`, 2 `||`, 3 `;`, 4 `|`;
  * the assignment spans, inherited from enclosing `sh -c` steps
    first;
  * the word spans.

  It requires `text.len < 2^30`, `list.len < 2^24` and `work.len <
  2^30`. `work` holds the words of each open `sh -c` level.

## shared/json_read.lsrk

`serde_json::from_slice::<T>` (serde_json 1.0.157, serde 1.0.230) for a
derived record type T: the typed read in `read_json` (loop/src/lib.rs)
after the file read. Stable since 2026-12-16. It imports `base_pull`,
`base_skip_field` and `base_unquote` from the vendored base JSON files
(snapshot 007, unchanged in vendor/base/). In the joined graph those
names come from process.lsrk, which joins the same bytes.

* `lo_json_read(schema: Slice[u64], names: Slice[u8], root: u32, s:
  Slice[u8], edit cells: Slice[u64], edit text: Slice[u8], edit work:
  Slice[u64], edit message: Slice[u8]) -> u64`.
  * On success it returns `text_used<<32|cells_used`.
  * Where serde_json refuses s, it returns `TOP|n`, with the error's
    Display (`… at line L column C`) in `message[0..n]`. The
    `read_json` text is `"{path}: {message}; remove the corrupt cache
    entry and retry"`.
  * When a slice is short it returns `TOP|LONG|k<<32|need`. k names
    the slice: 1 cells, 2 text, 3 work, 4 message. need is a lower
    bound on its length (exact for message). Grow that slice and call
    again.
  * `TOP|BAD` (`1<<61`) means a malformed schema.
  * Let F be the most fields in one struct of the schema and W the
    deepest run of Options. These sizes always suffice: `text.len >=
    2*s.len`, `cells.len >= 1+(1+W+F)*s.len` and `work.len >=
    (7+F)*(s.len+1)`. All four lengths must be below 2^30.
* The schema is u64 descriptors; a type is the index of its first word.
  Names are spans (`start<<32|count`) into `names`.
  | Descriptor | Type |
  | --- | --- |
  | `[1]` | bool |
  | `[2\|bits<<8, name]` | u8, u16, u32, u64 (usize is 64, named "usize") |
  | `[3\|bits<<8, name]` | i8 to i64 |
  | `[4]` | f64 |
  | `[5]` | String |
  | `[6, inner]` | Option |
  | `[7, inner]` | Vec |
  | `[8, value]` | BTreeMap<String, value> |
  | `[9\|n<<8, t1..tn]` | tuple |
  | `[10\|n<<8, name, then per field: name, type, default cell, flags]` | struct of at most 64 fields in declaration order; name is the deserialization name, after any `rename` |

  Flags: bit 0 is `#[serde(default)]`, and the default cell fills an
  absent field. Bit 1 marks an Option field, which reads as None when
  absent from the object form.
* The value is one cell, `cells[0]`, plus blocks after it:
  * bool is 0 or 1; integers are their bits (signed ones sign-extended);
    f64 is its bits.
  * A String is a span into `text`.
  * None is all ones; `Some(x)` is span(at,1) of a one-cell block.
  * Vec, tuple and struct are span(at,count) of their cells in order.
  * A map is span(at,count) of count key/value cell pairs, sorted by key
    bytes, keeping the last of equal keys.
  * Empty containers are span(0,0).
* Every rule the derive and serde_json's typed entries apply is covered:
  * IgnoredAny for unknown fields, at any depth and without the
    recursion limit;
  * duplicate fields, including a second spelling of the same decoded
    key;
  * missing fields; the array form of a struct; tuple lengths;
  * integer ranges, as `invalid value: integer …`;
  * floats in messages as serde_json writes them;
  * strings in messages with Rust's `str` Debug escaping (rustc 1.100.1);
  * every error's line and column.
* Not modelled: enums, `flatten`, `alias`, `deny_unknown_fields`,
  default functions, `skip_deserializing`, `cfg` fields. Schema
  generation in `shared/oracle/json_ref.py` stops on any of them.
* `shared/oracle/json-schemas.json` holds the schemas of the types
  `read_json` reads, generated from the pinned Rust by
  `shared/oracle/json_ref.py`. Their roots are Holder (lease.rs),
  Receipt (gate.rs), Qualification (receipt.rs), CheckReport
  (checks.rs) and Declarations, `BTreeMap<String, Vec<(String, usize,
  String)>>` (checks/declared.rs). Copy the words, or run json_ref.py
  for another type; it prints the schema.
* `hourly::Record` is read only by tests, and it needs `flatten` and
  enums, so no schema covers it.
