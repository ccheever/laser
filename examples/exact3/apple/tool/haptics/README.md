# Apple tool haptics

This group owns the AHAP reader, cue selection, resource staging and
playback source generation. The production K build follows `order`.
The ship tree and Swift sources stay unchanged.

| Rust item | K entry point | State and result |
| --- | --- | --- |
| ahap::Validation, audio, waveforms | at_ahap_validate | K returns the audio bit and decoded paths in encounter order. |
| ahap::validate | at_ahap_validate | K normalizes a private byte copy, reads dictionaries, checks timing and parameter families, and returns the first error. |
| haptics::Patterns, Default | at_haptics_select | K creates the ordered cue and file frame. An empty map and log create the default. |
| Patterns::read | at_haptics_for_manifest, at_haptics_for_value, at_haptics_select | K looks up apple.haptics, normalizes names, requests resources, validates patterns and collects original bytes. |
| Patterns::for_plan | at_haptics_for_value, at_haptics_admit | K decides which plan facts to request and when to refuse. |
| Patterns::stage | at_haptics_stage | K orders directory removal and confined writes, selects byte spans and renders errors. |
| action_prefix | at_haptics_prefix | K chooses the session, capture, origin or worker slot. The caller lends the corresponding static string. |
| link_press | at_haptics_press | K selects PressFeedback.swift and emits the hook. |
| Patterns::link | at_haptics_link | K emits the ordered source names, header and Swift, including the impact alias and fallback. |
| tests/haptic_playback.rs | oracle/probe.lsrk | The original tests remain Rust. K constructs both argument lists. The macOS runner supplies the output path, compiles and runs each probe. |

## Calling the job

The build owns the validated plan, manifest, filesystem handles and
initialized output windows. K owns the token, string, cue and resource
arenas during a call. A positive frame length publishes just that prefix.
A negative length asks for capacity. Zero from a frame writer rejects an
invalid exchange or failed allocation. Discard unpublished bytes on failure
or trap. Each frame and log must fit a u32 slice. A blob is a u32
little-endian byte length followed by those bytes.

* AHAP success starts with a byte for audio and carries one blob per
  waveform. A refusal starts with 2 and carries UTF-8 text.
* Lend a prevalidated JSON document to `at_haptics_for_manifest`, or
  a mapping flag and ordered pairs of cue and path blobs to
  `at_haptics_select`. Start with an empty job-local log. A tag of 3
  requests a read, with a u32 offset and the remaining path bytes.
  Append that offset, a path blob, status byte (0 data, 1 error) and
  result blob once. Resume with the same inputs and extended log.
  K checks offset and path and reuses earlier receipts. Drop the log
  on cancellation or completion.
* When the caller already has a typed Value, use `at_haptics_for_value`.
  Each input pair gives a tag and an exclusive end in the borrowed text
  buffer. Tags 3 and 4 open and close an object. Tags 5 and 6 lend a key
  and a string. Tag 7 lends an opaque non-string, non-object value.
  Only keys and strings advance the byte position. K checks spans and
  nesting, constructs its private token arena and calls the same resolver
  as the JSON reader. The two input forms share the read protocol.
* A final selection begins with the audio byte and u8 cue count.
  Each normalized cue has a u8 plan ID and a path blob. Sorted name
  and contents blob pairs follow. The haptics job keeps this immutable
  frame until staging and linking finish. A refusal has the same format
  as an AHAP refusal.
* Start admission with the count, zero answered and false. Results 1
  through 4 request commands, press, gesture and world presence, in
  that order. Return the requested number and fact. Propagate a failed
  world lookup immediately. Zero accepts and a larger length publishes
  the error. Admission receives only success or the error.
* For staging, retain the original directory existence flag. Start at
  cursor zero with no error. The six u32 cells hold the operation, next
  cursor, name offset and length, and data offset and length. Operations
  are done, remove, write and error (0 through 3). Advance only on
  success. On failure resubmit the current cursor with the error.
  Only use cursors issued for that selection. Release the job on exit.
* Link output is newline-separated relative source names, NUL, header,
  NUL and Swift. The press hook omits the header field. The caller
  appends each part once and releases the frame.

## Reproduction

Run `./check.sh` from this directory with `LASER`, `LASER_LEAN_CHECK`,
`K_PIN`, `EXACT3_PIN`, `RUST_TREE`, `CARGO_TARGET_DIR` and
`LASER_CACHE_DIR` exported. Use the matching compiler, the pinned Rust
workspace and toolchain, offline Cargo dependencies, Python 3, Node,
Clang and `kmutate` on PATH. The recorded run used compiler 3214567e,
Rust 1.100.1 and Exact3 fa6a2bcc. The checker verifies the vendored base
files against the newest numbered snapshot and the plan cue names
against the lead's table.

* `./check.sh build` joins committed K and builds a native archive and
  ABI bindings. It runs without `RUST_TREE` and without regenerating K.
* `./check.sh` runs the oracle, replays, integration tests and fresh
  mutations. It writes logs, generated samples and `evidence.json` to
  `$CARGO_TARGET_DIR/at_haptics`. A separate scratch copy of the Rust
  workspace holds the instrumented sources. Use a separate target for
  each checkout tested concurrently. The recorded run exits 1 on the
  stock Swift line ceiling. See [REPORT.md](REPORT.md).
* `./check.sh storage` runs just the default check's separate storage
  failure tests. The scratch Wasm builds inject refusals at three
  producers and verify that each caller rejects the failed job. Their
  commands and fault results go to `storage.json` alongside the evidence.
* `./check.sh --refresh` deliberately replaces the two committed
  JSONL vector files with harvested results. Normal checks compare them
  without writing to the checkout. Copy reviewed evidence separately.
* `./check.sh bench` writes `baseline.json`, `noise.json` and
  `scaling.json` under the same scratch directory. It times seven
  alternating pairs of 20,000 mixed validations, checks Rust/Rust
  noise and compares three sizes each of three large workloads.

On macOS the native Laser subprocess uses the SDK from `AT_SDKROOT`,
`SDKROOT` or `xcrun --show-sdk-path`, in that order. A scratch Clang
launcher delegates native links to the system linker. If `wasm-ld` is
missing, the checker exposes the selected Rust toolchain's `rust-lld`
under that name in scratch. The macOS execution probes require
`xcrun` and Swift. Other hosts still replay the two argument lists.

The adapter lends fields from an existing serde Value without JSON
serialization. It supplies external plan facts, executes filesystem
operations, retains the opaque frame and copies published output into
caller-owned Rust types. The original test fixture imports BTreeMap.
The adapter keeps no cue map. Test indexing calls `at_haptics_cue`
for a checked span in the frame. A test-only transparent wrapper borrows
the validated str for the original indexing assertion.
The confined filesystem dependency
uses the stamp group's K implementation and host shim. The runner swaps
the two source bodies in scratch, retaining their test suffixes verbatim.
It runs the unmodified playback target separately from the K-driven probes.

Scaffolding is excluded from ported lines. The oracle contains 858 Rust
lines, 698 Python lines, 72 JavaScript lines and 209 K lines. Its four
adapter files add 281 Rust lines including the build script. The vendored
stamp host shim adds 273 Rust lines. Generated bindings stay in scratch.
