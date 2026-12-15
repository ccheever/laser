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

Source the lane environment or supply LASER, LASER_LEAN_CHECK, K_PIN,
EXACT3_PIN, LASER_CACHE_DIR, CARGO_TARGET_DIR, RUST_TREE and the pinned
Rust toolchain. The check uses scratch below CARGO_TARGET_DIR.

* `./check.sh k` builds isolated K with Lean and replays the module cases
  without Rust source. `./check.sh observed` runs the captured cases.
* `./check.sh differential` adds the isolated reference, captured cases,
  generated comparisons, skipped-binding checks and combined build.
* `./check.sh` also runs Cargo in a disposable copy, compares publications
  and diagnostics, regenerates observed cases, runs kmutate and writes
  evidence.json. It exits unsuccessfully if integration fails. See
  [research](research.md) for the stock failures. `./check.sh bench`
  prints paired samples. All Cargo tests run offline with the lockfile.
* To reproduce the separate stock failure comparison, set TMPDIR to
  `$CARGO_TARGET_DIR/hookcheck` and run `python3 -B oracle/stock.py`.
  This restores the scratch crate and runs the exact cases listed in
  oracle/stock-tests.json. A failed stock assertion gives a nonzero exit.
* In addition to the original tests, oracle/form_inputs.rs includes
  the pinned form helpers in a disposable Cargo target. It compares
  16 publications and checks retained_source independently. The target
  is removed before the full suite. Neither failing gate is waived.
  oracle/exchange_inputs.mjs uses 160 generated input schedules to
  exercise the runner and rebuild arms. The native Chromium schedules
  remain outstanding. These checks are reported separately.
* The sibling plan, projection, admission, expression and focus
  providers supply frozen input facts. The Rust adapter converts
  these and the caller's Page and Edit ranges. It invokes the sibling
  writer capability and materializes legacy results. The browser owns
  the event loop. K owns selection, reduction, output and failure.
* The three updated files use source and test hashes in oracle/sweep.json.
  The six unchanged files retain the original sweep and compiler pin.
  The adapter trace requires all batch calls, and a separate trace checks
  every component including the ones now called inside K. Each public
  binding must fail its own skipped-call probe.

The nine production files contain 1,869 K lines. Separately, the
handwritten adapter in oracle/adapter has 623 lines, the test harness
has 2,336 lines including the private K tests, and check.sh has 10.
The two TSVs hold 3,201 data rows. Generated bindings and vendored
base and plan code are excluded. The adapter returns a borrowed Cow in
normal mode after checking the K bytes and an owned Cow for audit mode.
It still allocates a temporary buffer to check the borrowed case.
