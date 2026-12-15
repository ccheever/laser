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
| ColdControls::actions, ordered, bind_action, activation, cold_doors | web_hooks_actions, web_hooks_ordered, web_control_emit. Hooks owns recorder order, sampling, binding, replay and cleanup bytes. |
| Hooks::for_plan, Hooks (adopt_discrete, startup_restore, cold_ime, continuation, presses, text_node, change, ordinary) | web_control_hooks reduces node facts. Caller retains WebHooks with flag, reader, optional text site and gesture tables. |
| Hooks::event_dispatch, activates_early, restores_at_startup | web_hooks_dispatch, web_hooks_early, web_hooks_restores. Read only. |
| Hooks::boot_turn, finish_adoption, activation, bootstrap, retire, rows | web_control_emit and web_hooks_rows write the selected script or row field. Parent retains the accepted strings. |
| activate | web_hooks_activate returns insertion and edit information. Page owns final commit and releases a rejected draft. |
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

* `web_hooks_initial` constructs the document mask. The property byte per
  site uses bits 0 and 1 for disabled and inert. Feed `web_control_hooks`
  the included node rows described in hooks.lsrk. `web_hooks_type`,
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
* `web_hooks_activate` returns a publication action, with -4 selecting
  the missing writer diagnostic (literal 10). Zero leaves the page
  unchanged. For 1 or 2 the draft contains the original page plus the
  inserted bytes. For 2, prepare a continuing activation before publishing.
  Shift the page's views and apply the edit only on successful completion.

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
* The caller owns the plan, projections, admission, event lowering,
  expression evaluation, reader storage and view shifts. The adapter
  traverses the Rust projections and packs them into K input rows. It
  materializes the legacy Rust structs and strings, including empty row
  fields, and invokes the sibling admission capability. K owns the masks,
  template expansion, exact browser bytes and refusal decisions. The
  browser and its event loop are outside this synchronous generator.
  The lead still needs to supply the same frozen inputs without Rust.

The seven production files contain 1,676 K lines. Separately, the
handwritten adapter in oracle/adapter has 574 lines, the test harness
has 1,377 lines including the private K tests, and check.sh has 10.
The two TSVs hold 3,201 data rows. Generated bindings and vendored base
code are excluded. The adapter returns a borrowed Cow in normal mode after
checking the K bytes and an owned Cow for audit mode. It still allocates
a temporary buffer to check the borrowed case.
