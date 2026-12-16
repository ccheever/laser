# Hourly replay

This group follows [the Loop plan](../PLAN.md). It covers five files,
2,594 pinned Rust lines. The [ledger](coverage.csv) records evidence
per file. All changes are experimental. The shipping crate stays Rust.

## Interface and ownership

Read K names below with the prefix `lo_replay_`, except constants
(`LO_REPLAY_`) and records in [types.lsrk](../types.lsrk). A projection
is a table of words, not a reference to a Rust object.

| Pinned Rust item | K entry or representation | Ownership and remaining boundary |
|---|---|---|
| layout::row_directory, early_target | directory, early_target | K frames each field for the shared digest and returns the hex name. |
| jobs_for, jobs_with_timings | members, jobs, priority | K computes catalog memberships, selects the representative, assembles job rows and calls schedule for publisher edges. Rust lends catalog and artifact observations. |
| product_phase, artifact_key, early_row, early_rows | layout, product, artifact, early | K filters the supplied key and decides pool use. Rust obtains Plan keys and materializes names. |
| compilation_job | compilation | K emits ordered resource IDs including the build directory. Rust converts IDs to owned strings. |
| Dispatch, new, with_timings | layout, directories, jobs | K finds the first duplicate private directory. Rust calls the artifact and limits providers and keeps the output strings. |
| early_targets, first_target, live_targets | targets, early_target | K publishes retained indices in order and the first pool size. Rust projects resource membership and returns strings. |
| replay::Run, WORKERS | LoRun, WORKERS | The caller lends three words per start. The execution default is 18. |
| simulate, estimate | simulate, views, durations | K owns fallback seconds, readiness, accounting, admission and completion. The host publishes the recorded prefix to the Rust callback on return. |
| Projection, from_record, durations, shared_writers, overrun | views, project_rows, durations, ceiling, overrun, report | K publishes both LoProjection views, ranks, real writer IDs and the winning temperature, computes growth and formats the replay reason. Rust materializes both job lists. |
| timings::FILE, RECORD_PATHS, AUDIT_SOURCE, MAX_PHASE_SECONDS, DATA, HOSTS | FILE, paths, AUDIT, PHASE, data, host | K recognizes path families and orders hosts. Rust retains public constants. |
| Locations, read, in_revision, checkout | step, resolve, diagnostic | K sequences file probes, builds both git requests and decides errors. Host owns the OS calls and returned string. |
| Evidence, Timing, Timings, load, checkout, parse, parse_at, get, values | decode, parse, compact, lookup, diagnostic | K validates UTF-8, decodes JSON, charges lines, checks totals and compacts the effective readings through an arena of LoTiming. Rust owns the projected Strings for borrowed Timing references. |
| identity, collisions, unit_file, is_data | identity, first, paths | K chooses preparation and the first repeated identity. Rust renders declarations. |
| Refusal, refusals | audit, host, assign, provisional, ceiling, writer_error, report | K matches both host lists, orders missing identities, writes provisional JSON and checks writer growth. Rust invokes command selection, groups refusals and formats some errors. The policy comparison uses lo_policy_bounds. |
| appended, concurrent_conflicts | prefix, conflicts | K compares LF-terminated lines and branch evidence sets. The adapter formats line and command diagnostics. |
| replay_tests::acceptance and both test modules | unmodified reference files | The two modules stay Rust. The acceptance helper is called from other crate code. |

## Wire contract

The caller keeps each loan alive until the last consumer returns. Only
the K operation writes scratch while it holds the loan. Drop all scratch
on a trap. Size refusals publish no table. Reissue pure calls with more
room. Table IDs and counts fit u32. A span packs start above count in
one u64. Optional spans use all ones for absence. Real empty strings
have count zero. Scalars use binary64 bits. Catalog text and job names
come from UTF-8 Rust strings. Raw JSON entries check UTF-8 in K.

* Jobs use the nine scheduler words in the plan. Each input row to
  jobs carries membership span, undeclared flag, presence and reading.
  The publisher edge slice follows the concatenated read lists. The
  simulation uses one more offset than rows and the final row is the
  compilation. The four result words are visits, limit, run count and
  finish bits. Codes 1 and 2 retain the committed run prefix, 3 asks
  for storage, 4 rejects shape and 5 signals checked slot overflow.
* Timing rows store command span, optional preparation, run and build
  bits and evidence. Each sorted slot stores effective, last measured
  and last apportioned row. Keep the table, rows and bytes together.
  Compact stages all effective rows before reusing storage. The resulting index retains only the chosen reading per key. Lookup accepts either consistent table. Parsing
  reports lines charged, key count, bytes written and error column.
* Operation 1 of step starts with a 32-byte header followed by path
  bytes. The words are flags (revision and required), old path, new
  path and revision. State words 0–15 follow the plan. Words 16–17
  keep the choice and first probe. Request 1 grows the loan, 6 is
  stat and 20 invokes read, ls-tree or show (flags 3–5). Completion
  words carry sequence, result length or presence, error, handle,
  generation and listing length. No handle remains live at a callback
  boundary. Terminal cancellation discards pending output. The caller
  must preserve the input and state across resumptions.

* The views entry takes six words per real job. It reads layout flags,
  early admission, priority, timing seconds, build seconds and evidence.
  Two local LoProjection records describe contiguous duration and rank
  arrays. Duration arrays include an extra compilation value. Writer IDs
  index real jobs only. The Rust loan also supplies exclusive names and
  the optional fallback times for estimate.
* An overflow response publishes the trace prefix before Rust executes
  an overflowing addition. The actual overflow-checks setting determines
  whether the caller unwinds. If the sum wraps, K reruns unchecked and
  the overlay skips the already published prefix. Only complete scans
  contribute to the externally visible work counter.

## Reproduction

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and
RUST_TREE. An unpacked reference also needs EXACT3_PIN. Run
`bash check.sh` from this directory. Use a private build tree. Cargo
uses the reference toolchain offline with the lockfile. The script
stages K without Rust, builds both targets, replays both example sets,
checks seeded mutations, captures stock answers, runs generated inputs
and compares the original tests with the native overlay. Two separate
reference copies have a local git index because tests ask git for
tracked paths. Neither test file is rewritten. `bash check.sh bench`
prints paired raw nanoseconds and requested heap bytes.

The Rust harness in oracle/*.rs has 602 lines including the 107-line
benchmark and 53-line shared packet encoder. The adapter in
oracle/adapter has 631 lines. It also reuses the 125-line units report
encoder and extracts the policy loan and bounds adapters for the
separate policy comparison. Python stages the overlays, including
short inline replacements in expand.py. JS feeds the Wasm ABI.
Harnesses, generated bindings and vendor copies earn no port credit.
See [research](research.md) for limitations and the evidence boundary.

A separate three-group check stages schedule, policy and replay with
the lead's join helpers and shared declarations. It checks record
transport only. The full crate join is still blocked by the parent
ledger. The generated comparison checks one million inputs for each
of thirteen interfaces. Separate replay fixtures cover both temperatures. The check uses saved mutation results only when
the input digests match. The initial order and two prior source snapshots under oracle/history
reconstruct the graph on which the earlier samples ran. Their counts
exclude the two edited files. oracle/arith.py checks the replacements,
and oracle/guards.py checks previously missed conditions. The linked
library must pass every unmutated vector regardless of cache hits.
