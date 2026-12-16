# Control hooks

This group takes immutable projections of the authored and lowered plans.
The controls group owns admission, needs and specialized text and ordinary
writers. Events owns handler facts. Hooks owns the reduction, cold script,
shared writer, restoration and DOM fragments. One synchronous call builds a
private draft. The caller owns the destination and publishes only a successful
prefix. The page owner installs the result and retains region edits.

| Rust surface in web/src | K interface and state |
|---|---|
| control::admission, gesture_values, needs, Needs, readonly_diagnostic | Controls group modules and WebNeeds. Borrow their decisions. |
| COLD_MODELS, drain_button, textarea_markup | web_control_emit. Hooks owns constants, interpolation and escaping. |
| retain_focus, row_kind, readonly | web_hooks_retain_focus, web_hooks_row_kind, web_hooks_readonly. Borrow reachability, binding and node facts. |
| ColdControls (routed, press, control_press, reader, submit, mounted_reader, mounted, discrete, choice_reader, range_reader, calendar_reader, calendar, select_reader, checked_reader, unread, gesture_values, single, text_inputs, no_textarea) | WebColdControls and flags in declaration order. The page owns the frozen selection. |
| ColdControls::actions, ordered, bind_action, activation, cold_doors | web_hooks_actions, web_hooks_ordered, web_hooks_action, web_control_emit. Hooks owns recorder order, sampling, binding, replay and cleanup bytes. |
| Hooks::for_plan, Hooks (adopt_discrete, startup_restore, cold_ime, continuation, presses, text_node, change, ordinary) | web_hooks_project selects sites and owns the WebHooksRow arena and reduction. Caller retains WebHooks with flag, reader, optional text site and gesture tables. |
| Hooks::event_dispatch, activates_early, restores_at_startup | web_hooks_dispatch, web_hooks_early, web_hooks_restores. Read only. |
| Hooks::boot_turn, finish_adoption, activation, bootstrap, retire, rows | web_control_emit and web_hooks_row_batch write the selected script and all eight row fields. Parent retains the accepted strings. |
| activate | web_hooks_patch prepares both bodies, edits the page and shifts all ranges. Page owns final commit and releases a rejected draft. |
| control_emission::ROW_PLACEMENT, PAYLOAD, CHECKED, NUMBER, CONTROL | web_hooks_literal, immutable bytes selected by audit mode |
| owned, routed_payload, parts | web_hooks_owned, web_hooks_payload, web_hooks_parts and web_hooks_error. K owns property scan, decimal conversion, ordered expansion and anchor validation. |
| RowHooks::default and fields | web_hooks_defaults. The row owner holds attrs, record, binding, rebind, listeners, retire, after_patch, mount, press and click plus dispatch, focus, reach, margin, event, input and window flags. |
| RowHooks::placement, drop_child, remove, runtime, row_runtime (test only) | web_hooks_literal, web_hooks_remove, web_hooks_runtime. Hooks owns substitution and failure. The test helper uses defaults. |

## Calling the writers

Join the files in [order](order) after events and controls. The standalone
check takes their writer and diagnostic declarations from the matching
checkout. The lead join builds both groups in full. No extra shared record
definitions are needed. Each call borrows one generation of UTF-8 fields
and returns before the owner is allowed to retire them.

* `web_hooks_project` takes the eight initial booleans in declaration
  order as bits 0 through 7, with transaction split at bit 8. Each site
  supplies seven words. The first packs inclusion, needs control,
  managed text, textarea, bound, unconditional, listened, value and
  editable. The next three pairs give start and length for type bytes,
  handler tags and binding words. A binding is the dataset predicate
  followed by the code offset and length. Supply one offset per string
  and a final end offset. The three returned words hold flags, reader
  and the byte boundary between targets and keys.
* `web_hooks_retain_focus` takes one byte per node. Zero means no
  binding. The low bit is reachability. The remaining bits encode
  false, true, unknown and non-boolean as 0, 1, 2 and 3.
* `web_hooks_initial` constructs the document mask. The property byte per
  site uses bits 0 and 1 for disabled and inert. Feed `web_control_hooks`
  the included node rows described in project.lsrk. `web_hooks_type`,
  `web_hooks_slider` and `web_hooks_events_word` supply type and event
  bits. The result holds a u64 mask and the controls reader, with tag 5
  for None. The low 44 bits follow the Rust bool fields in order. Bits
  44, 45 and 46 indicate a known text site, gesture keys and audit mode.
  The full mask lives in the table addressed by WebHooks.flags. Keep
  site zero valid. `web_hooks_gestures` takes increasing field IDs.
* Cold masks use the low 19 bits in declaration order. `web_hooks_writer`
  requests the admission writer capability for the selected path. For
  operation 10 it guards rows. `web_hooks_row_flags` extends the controls
  mask with bit 14 for ordered rows. Parts 0 through 7 of `web_hooks_rows`
  return attributes, record, binding, optional rebind, listeners, press,
  click and retirement including the caller's suffix.
* Negative lengths discard scratch. Retry -1 with more space. -2 reports
  malformed UTF-8 and -3 an invalid descriptor or operation. For parts
  and runtime, -4 minus the zero-based failing index selects the first
  failed anchor. Pass its name to `web_hooks_error`. Both anchor search
  and replacement run in K. The placement and audit constants are
  obtained from the K library when building the Rust interface.
* `web_hooks_row_batch` returns nine string endpoints followed by row
  flags, dispatch, rebind presence and text input. The action writer
  takes the extended-event predicate for each handler. K selects
  the callback and computes the reduction.
* `web_hooks_patch` receives pairs of u64 endpoints. Only a successful
  insertion changes them. Descriptor word 0 is 0 for no action, 1 for
  insertion, 2 for insertion and a continuing edit. The next three
  words give insertion start, insertion end and page end. Any suffix
  is the continuing body. Error -4 selects missing writer literal 10.

| web_control_emit operation | Inputs | Mode bits from low to high |
|---|---|---|
| 0 | Textarea value or empty | None |
| 1 | Cold flags, HTML, unread site IDs | Active, retain focus |
| 2 | Cold flags | Shaped, multiple, extended handlers |
| 3 | Cold flags | None |
| 4 | Hook flags | Development, platform, presses |
| 5 | Hook flags and refusal expression | Presses |
| 6 | Button and action | None |
| 7 | Hook flags | None |
| 8 | Hook flags | Adopting |
| 9 | Hook flags, targets, keys, optional text site | Startup, choices |

## Reproduction and scope

The check takes LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN,
LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE from the environment.
It uses the pinned Rust toolchain for the oracle and the Cargo lockfile
offline. Scratch files live in `$CARGO_TARGET_DIR/hookcheck`.
The current results use K commit 3214567e49a7c269f30b969994aa3e2fde1541a2
and rustc 1.100.1.

* `./check.sh k` builds isolated K with Lean and runs the fixed and
  private tests without a Rust tree. The Wasm replay includes the captures.
  `./check.sh observed` runs those captures on the three K test arms.
* `./check.sh differential` also regenerates Rust answers, compares
  generated inputs, tests missing anchors and exact adoption, exercises
  the 31 skipped bindings and 32 adapter returns, and builds the four
  groups together. Every K test file must complete with all expected
  names and statuses in the compiler's version 2 report.
* `./check.sh` adds fresh Cargo suites on each side, stock captures,
  publication comparisons and the active mutation campaign. It writes
  `evidence.json`. A successful stock comparison requires equal failed
  names and counts by target, an observed K path and equal outputs.
  Any failed upstream suite still blocks rung 3. See
  [the audit response](AUDIT-RESPONSE.md) for the remaining test inputs.
* `./check.sh bench` runs optimized writer pairs. The full check also
  times the original root-submit test in separate processes with tracing
  disabled. That measurement includes startup and the Cargo test profile.
  It cannot establish optimized end-to-end parity.
* `oracle/mutate.py` tests a joined copy against the committed Wasm
  vectors, private K tests and independently generated Rust guard answers.
  The check reruns hooks.lsrk. The eight unchanged files keep their
  earlier compiler pin in a separate historical section. The campaign
  key includes source, test and input hashes, compiler pin and vendor hash.
* The sibling plan, projection, admission, expression and focus providers
  supply frozen facts. Rust transports them and the caller's Page and Edit
  ranges. It invokes the sibling writer capability and materializes legacy
  results. The browser owns its event loop. K owns selection, reduction,
  output and failure. The adapter returns a borrowed Cow after checking
  the K bytes in normal mode and an owned Cow in audit mode.

## Sizes and transport

The nine production files contain 1,869 K lines. The adapter has 730
lines of Rust and Python. The oracle has 3,084 other lines including
private K tests. The shell driver has 10. The three TSV files hold
3,345 rows. These counts exclude generated bindings and vendored code.

The destination grows through the last representable u32 length using
fallible reserve. At the limit a further retry returns a capacity error.
The transport splits owned strings, textarea values, page and retirement
text, payloads and verbatim writer fields on UTF-8 boundaries. For audit
properties K sees 16 bytes or more of lookahead when available. The
longest property spans 13 ASCII bytes plus the boundary check. K renders
both the whole window and its overlap. The host removes the matching
suffix. For verbatim fields K supplies the field order and repetition
in a layout containing one-byte references. User input is never scanned
for those references. Tests force these paths with 32-byte windows.

The direct ABI still uses u32 slices and packed offsets. In particular
the complete encoded plan pool, row-runtime substitutions and packed
template pairs must fit that ABI. The tests do not allocate a 4 GiB
destination or establish support for an arbitrary oversized aggregate.
