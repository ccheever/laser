# Web records

The interface follows [PLAN](../PLAN.md). The table maps the calls and their remaining dependencies.
See [coverage](coverage.csv) for the subset exercised. The publisher keeps
the compiled plan, immutable source map and input identities. Each call
borrows those facts for one generation. K owns its temporary arrays and
decisions. The caller owns the returned bytes or rows only after success
and drops them with that generation. On a trap discard the entire draft.
Text uses UTF-8 bytes, indexes use u32 and totals use u64. Writers return
the length or -1 for no space, -2 for malformed text and -3 for invalid tags.

| Rust in web/src | K counterpart | State and release |
|---|---|---|
| diagnostic STATIC, REGION_FALLBACK, REPEATED, CREDENTIAL_ADDRESS, INPUT, URL_CONTINUITY, IO, USAGE | WEB_RECORDS_* and web_records_catalog | K constant catalogue in declaration order |
| diagnostic refusal, compiler_refusal, usage | web_records_refusal, web_records_compiler_refusal, web_usage, web_records_step, web_records_leaves | K selects fields, remedy and range, receiver owns diagnostic and envelope |
| provenance Provenance { version, inputs_sha256, elements }, why | WebProvenance, web_records_table, web_why | K emits ordered fields, checks version and searches ranges. The caller drops input rows |
| range, write, declared, binding, command, location | web_records_location, web_records_binding, web_records_write_key | source map supplies spans, K resolves endpoints and byte key |
| key, input, consulted_input, read_input | web_records_key, web_records_path, web_records_path_end, web_records_consulted, web_records_input_error | K chooses names and errors. The host performs reads and existence probes |
| NodeRanges new and range, Lines | web_records_source, web_records_lines, web_records_indexed | K builds line starts, projection retains per-source index until document ends |
| Selections, site_css, sites, selection_expression | web_records_plan, web_records_site_css, web_records_sites, web_records_expression | K walks the shared plan, selects baked sites and styles, chooses origins and emits expressions. Rust retains the selection program |
| build_record Recording { toolchain, previous }, Receipt | WebRecording, WebReceipt | publication owns one attempt and drops rejected candidates |
| build_record refusal, why | web_records_build_refusal, web_build_record_why | K checks toolchain, app, directory, target and step in order |
| Receipt new and stage | web_records_build_fields, web_records_inputs, web_records_stage, web_records_step | K loads WebFile maps and builds ordered changes and sidecar. Host executes clock and file requests, output owns persisted guard |

The contributor tools stay in Rust for the package runs. The separate
fixture comparison exercises these K operations on the original inputs.

| Test helper | K counterpart | Boundary |
|---|---|---|
| inline_scripts | web_records_inline | K concatenates the script bodies and reports -3 for the Rust missing-close panic |
| filename | web_records_filename | K escapes percent and slash and appends the extension |
| byte_failures | web_records_ceiling | K compares and renders one column for a matched or absent row |

## Shared modules

The group imports [the plan view](../shared/plan_view.lsrk) and
[the publication file map](../shared/file_map.lsrk). Laser resolves
modules beside the importing source. The build stages the published
files unchanged beside the scratch root. evidence.json records each
source hash, each module's `lsri_hash` (an ABI identifier that does not
change when only a function body does) and the sha256 of each emitted C
unit and of the archive, which do. A one-line body mutant is built in
the same run to show that the C and archive hashes tell it apart. The installed Rust
adapter imports the lead's conversion routines by path. Shared code
is counted only by its owner.

## Running and interpreting the checks

Source `~/k-port/env.sh` (it sets LASER, LASER_PIN, EXACT3_PIN,
LASER_LEAN_CHECK and EXACT3_BASE) and run `./check.sh` here. The pinned
Rust tree is EXACT3_BASE unless RUST_TREE names another copy; CARGO_TARGET_DIR
defaults to a directory under TMPDIR.
The scratch tree is a sibling of the Cargo target named records-check.
The check copies the pinned source into scratch, runs the private Rust
harvest, checks the committed vectors and runs native, sanitizer, Pilot
and Wasm replays. Next it builds a static K library and installs the
adapter in the scratch copy. The same test-only caller compares typed
carriers, a staged publication, refusal paths and cleanup on both sides.
The harness removes that caller and runs the original provenance tests,
a generated differential example, the full web package and a dependent.
The check fails on new test failures, incomplete builds or a failed
control. `./check.sh compare` repeats the final comparison from the
recorded suite outputs. In evidence.json, `stock_gate.passed` means
all observed failures reproduced in stock. `stock_gate.suites_passed`
requires both suites to pass. The former alone cannot earn rung 3.
Linux test processes cannot open Internet sockets.
The harness keeps the reference and the test source files unchanged.

Run `./check.sh rung2` to check the direct replays, native build,
installed carriers, provenance cases, independent comparisons and ABI
controls separately from the whole-package tests. This writes
`records-check/rung2.json` in scratch and leaves the full evidence
alone. Both commands require each diagnostic test to reach its own
K implementation. They also substitute the original Rust return for
each of the three calls in turn and require the trace check to reject
the substitution even when the value is correct. They then change a
field in each K response and check that the caller receives it. A dummy
K call followed by a Rust answer must fail each assertion. Additional
caller tests require marked K answers for baked CSS, provenance table
encoding and publication inputs. A second run with ordinary answers
must fail all three marker assertions. The large
refusal test allocates a final u32::MAX-byte buffer. Allow several GiB
of available memory for that test. The changes are confined to scratch. See [the audit response](AUDIT-RESPONSE.md).

Run `./check.sh bench` for repeated paired optimized samples on identical
nested paths, recording elapsed nanoseconds and peak RSS. After a run,
`./check.sh controls` reruns just the native bypass probes. For test-only
changes `./check.sh replay` checks the same K source and native hash,
replays the previously harvested vectors and refreshes the K counts.
It retains the existing integration results. Use `./check.sh seeds` to
repeat the independent Wasm mutations and the six native and Pilot
regressions in oracle/faults.py. Run `python3 -B oracle/sweep.py`
with TMPDIR set for the independent kmutate sweeps. A list of K filenames
restricts the sweep. The output TSVs are under TMPDIR. A full sweep
checks survivor rationales and writes mutations.json.

## Requests and return types

Each synchronous host operation belongs to one local table. The first
request uses serial 1 in that table. The five state words hold serial,
epoch, pending opcode, capacity and terminal status. Only a completion
with the matching serial, epoch, opcode, handle and byte count can advance
the request. Status 1 reports absence, 2 reports an error, 3 requests
canonical app lookup after revision validation and 4 cancels. Pending
writable files take the drop path on failed writes, flushes or persistence.
A cancelled owner invalidates the epoch. No pointer crosses calls.

| Opcode | Host or bridge action |
|---|---|
| 1 to 4 | Compiler input, provenance file, ordinary input, existence probe |
| 5 to 9 | Canonical output, directory stamp, sidecar read, K validation, optional app resolution |
| 10 to 11 | Start and sample the monotonic timer |
| 12 to 17 | Resolve parent, get filename, check output UTF-8, stamp stage, create temp file, lend app bytes for K encoding |
| 18 to 22 | Write, flush, persist without replacement, return a guard, drop rejected file |

K supplies the eight constant Id values during adapter generation. Runtime
calls receive fields from K as unsigned values, nulls and UTF-8 pool
offsets. The adapter copies those fields into Diagnostic, Envelope,
Range and BuildRecord. Retrying a short output buffer reuses the saved
read. The selected filename and the requested operation come from K.
An independent invocation uses another table. Cross-owner asynchronous
delivery is outside this synchronous boundary.

## Remaining Rust ownership

* Compiler node-to-span lookups, selection
  program lifetime, selection walks, mode and token maps and
  expression lowering remain in Rust. K identifies sources by index
  and builds the line offsets. Rust lends immutable text and ordered map entries to K.
  K serializes the table in declaration order. K accepts both object and positional provenance values.
  Some malformed typed values still lack exact serde messages.
* Receipt uses Rust path and temporary-file handles. K controls the
  sequence of reads, stamp checks, clock samples and writes. Rust
  assembles the publication context and passes the old and new URL
  lists to the pages owner. K decodes the previous inputs and desktop
  publication fields. K reads positional and named receipts and rejects
  duplicate optional fields. Nested typed validation remains partial.
* Root discovery, directory reads and writes, TOML and JSON loading,
  key comparisons, row lookup and failure ordering remain in the Rust
  fixtures. None of the three support files has standalone tests.

Keep the shipping Rust build. See [research](research.md),
[coverage](coverage.csv), [evidence](evidence.json) and
[coordination notes](NOTES.md).

## Scaffolding

The adapter has 960 Rust lines including fields.rs and 520 Python
lines for installation, integration and failure comparison. Rust
harvesting, differential tests and diagnostic probes have 1360 lines.
The benchmark adds 49 Rust lines. The remaining Python scripts total
1082 lines. K test helpers have 576 lines and the two JavaScript helpers
have 31. Generated ABI declarations, the test-only sources, dependency
copies and scaffolding are excluded from coverage.

The two [reduced cases](repro/) for null provenance and positional
receipts now run in the full replay. Run `python3 -B repro/run.py --rust`
with the same environment and a scratch TMPDIR to run them separately.
