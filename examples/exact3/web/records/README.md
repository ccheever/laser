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
| diagnostic refusal, compiler_refusal, usage | web_records_refusal, web_records_compiler_refusal, web_usage | K selects fields, remedy and range, receiver owns diagnostic and envelope |
| provenance Provenance { version, inputs_sha256, elements }, why | WebProvenance, web_why | K checks version and searches ordered ranges, reader drops input bytes |
| range, write, declared, binding, command, location | web_records_location, web_records_binding, web_records_write_key | source map supplies spans, K resolves endpoints and byte key |
| key, input, consulted_input, read_input | web_records_key, web_records_path, web_records_consulted, web_records_input_error | K chooses names and errors. The host performs reads and existence probes |
| NodeRanges new and range, Lines | web_records_lines, web_records_indexed | K builds line starts, projection retains per-source index until document ends |
| Selections, site_css, sites, selection_expression | web_records_site_css, web_records_sites, web_records_expression | K produces site JSON, chooses origins and emits expressions. Rust retains table walks and program rows |
| build_record Recording { toolchain, previous }, Receipt | WebRecording, WebReceipt | publication owns one attempt and drops rejected candidates |
| build_record refusal, why | web_records_build_refusal, web_build_record_why | K checks toolchain, app, directory, target and step in order |
| Receipt new and stage | web_records_inputs, web_records_stage | K builds ordered changes and sidecar, host executes clock and file requests, output owns persisted guard |

The Rust test support functions root, ratchets, inline_scripts, write_at,
read, read_counted, key_failures, json, write and byte_failures remain
fixture tools. They define no public production interface.

## Running and interpreting the checks

Set RUST_TREE, LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR and
LASER_CACHE_DIR from the pinned environment. Run `./check.sh` here.
The scratch tree is a sibling of the Cargo target named records-check.
The check copies the pinned source into scratch, runs the private Rust
harvest, checks the committed vectors and runs native, sanitizer, Pilot
and Wasm replays. Next it builds a static K library and installs the
adapter in the scratch copy. It runs the nine original provenance tests,
a generated differential example, the full web package and a dependent.
A failing package gives a nonzero exit after evidence and negative
controls are written. Linux test processes cannot open Internet sockets.
The harness keeps the reference and the test source files unchanged.

Run `./check.sh bench` for repeated paired optimized samples on identical
nested paths, recording elapsed nanoseconds and peak RSS. After a run,
`./check.sh controls` reruns just the native bypass probes. For test-only
changes `./check.sh replay` checks the same K source and native hash,
replays the previously harvested vectors and refreshes the K counts.
It retains the existing integration results. Use `./check.sh seeds` to
repeat the 23 independent Wasm mutations. Run `python3 -B oracle/sweep.py`
with TMPDIR set for the independent kmutate sweeps. A list of K filenames
restricts the sweep. The output TSVs are under TMPDIR. A full sweep
checks survivor rationales and writes mutations.json.

## Remaining Rust ownership

* Diagnostics cross as serialized bytes. Rust materializes Diagnostic
  and Envelope and supplies the original Id constants to Rust callers.
  The host reads the file K selected. The synchronous boundary has no
  publisher generation, cancellation or late-completion handling.
* Provenance derives, SourceMap lookup, the NodeRanges file cache,
  selection-table and mode walks, candidate and token maps, CSS names,
  lowering and program lifetime remain in Rust. K owns the byte ranges,
  path and decision rules, individual site and origin writers and JS
  assembly. The query accepts the tested object representation. Some
  typed schema errors lack exact serde messages.
* Receipt uses Rust paths, clock and temporary-file guards. It unpacks
  prior input rows and BuildRecord in Rust, and calls the pages owner
  for URL continuity. K owns the receipt checks, input merge and change
  order, byte splices, hashing and publication JSON. A successful K
  writer returns bytes for the host to stage. It never publishes itself.
* The three test-support files contain no standalone cases. They stay
  Rust. Their consumers include failures and ignored cases, so the
  coverage table leaves the helpers at rung zero.

Keep the shipping Rust build. See [research](research.md),
[coverage](coverage.csv), [evidence](evidence.json) and
[coordination notes](NOTES.md).

## Scaffolding

The handwritten adapter has 498 Rust lines including fields.rs and 179
Python lines for installation and integration. The independent Rust
harvest and generated-input harness have 600 lines, plus 49 benchmark
lines. The other Python harness scripts total 677 lines. The K test
helpers have 177 lines, and the two JavaScript helpers have 25.
The generated Rust ABI, test-only source, dependency copies and
scaffolding are excluded from coverage.
