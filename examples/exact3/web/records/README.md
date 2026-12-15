# Web records

The interface follows [PLAN](../PLAN.md). The table maps the intended calls.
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
| key, input, consulted_input, read_input | web_records_key, web_records_path, web_records_consulted, web_records_read_input | K chooses names and errors, host performs reads and existence probes |
| NodeRanges new and range, Lines | web_records_lines, web_records_indexed | K builds line starts, projection retains per-source index until document ends |
| Selections, site_css, sites, selection_expression | web_records_site_css, web_records_sites, web_records_expression | K associates node choices and origins, page retains program and rows |
| build_record Recording { toolchain, previous }, Receipt | WebRecording, WebReceipt | publication owns one attempt and drops rejected candidates |
| build_record refusal, why | web_records_build_refusal, web_build_record_why | K checks toolchain, app, directory, target and step in order |
| Receipt new and stage | web_records_inputs, web_records_stage | K builds ordered changes and sidecar, host executes clock and file requests, output owns persisted guard |

The Rust test support functions root, ratchets, inline_scripts, write_at,
read, read_counted, key_failures, json, write and byte_failures remain
fixture tools. They define no public production interface.

## Measurement plan

Run `./check.sh` with RUST_TREE, LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR
and LASER_CACHE_DIR set. Run `./check.sh bench` for repeated paired samples
of publication key conversion on identical nested paths. Compare elapsed
nanoseconds and peak process RSS for optimized native loops with equal
output checks. This is a leaf baseline only. Keep the shipping Rust build.

The initial oracle has 24 Rust lines, with a separate 30-line benchmark
and 29 lines of adapter installation code. None count toward the port.
