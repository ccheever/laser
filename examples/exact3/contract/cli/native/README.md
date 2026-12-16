# Native binding

This is the native group of [Contract CLI](../PLAN.md). This table fixes the
interface before implementation. See coverage.csv for implemented scope.
Numbers in the assigned ledger include the trailing empty segment per PLAN
and LEAD-NOTES (1,523 segments, 1,518 newline-terminated lines).

| Rust item (including reexports) | Planned K interface | Intended owner and publication |
|---|---|---|
| roster | cli_roster | Native validates manifest tags in order |
| data_words | cli_data_words | Native keeps first-error order and unique words |
| hatch_words | cli_hatch_words | Native retains authored list order or sorted object keys |
| HATCH_PLATFORMS | CLI_HATCH_PLATFORMS | Read-only platform order |
| hatches_on | cli_hatches_on | Native selects and sorts matching words |
| hatch_rows | cli_hatch_rows | Native pairs each sorted word with its mask |
| rust_hatches | cli_rust_hatches | Native chooses platform files and emits HatchKey and includes |
| rust_hatch_entry | cli_rust_hatch_entry | Native chooses host entry and watches |
| write_desktop_hatches | cli_write_desktop_hatches | Native stages install text and decides whether to write |
| android_entry | cli_android_entry | Native orders install and reach requests |
| android_reach | cli_android_reach | Native orders uses and permissions outputs |
| android_permissions | cli_android_permissions | Native combines granted permissions |
| derived | cli_derived | Native owns option scan and unique line/key pairs |
| android_write_permissions | cli_android_write_permissions | Native filters writing bindings and sorts permissions |
| app_text | cli_app_text | Native selects source entries in traversal order |
| check (parent-visible) | cli_native_check | Native orders placed views, fatal and deferred diagnostics |
| packages::Bound | CliBound | Native binding, shared kind 77, extension, root, class |
| packages::bound | cli_bound | Native selects and commits once per extension |
| packages::rust_packages | cli_rust_packages | Native stages modules, entries and watches |
| packages::plan_packages | cli_plan_packages | Native borrows plan and selects desktop target |
| packages::write_desktop_packages | cli_write_desktop_packages | Native decides whether to publish generated source |
| packages::implementation_imports (crate-visible) | cli_implementation_imports | Native chooses refusal or explicit overrides per module |
| slot::NativeSlot | CliNativeSlot | Native binding, kind 78, package, declaration, root, class, native |
| slot::NativeSelection | CliNativeSelection | Native binding, kind 79, optional slot and ordered watched paths |
| slot::native_slot | cli_native_slot | Native owns the single selection, watch order and first failure |

The caller retains manifests, plans and package documents throughout each
synchronous call. Native borrows their row IDs and owns scratch and the
published prefix. Drop unpublished output on refusal or trap. The caller
releases backing loans after consuming the result. Filesystem operations
belong to the host. No loan survives a host call. Preserve OS bytes until
display. Use the shared schema unchanged, then native sources in dependency
order, then replay cases. The package group currently supplies a ledger only.

## Implemented boundary

All five files are partial. The names above describe the target API.
These are the calls available to the lead today.

* `cli_native_manifest` modes 0 through 4 implement roster, data_words,
  hatch_words, hatches_on and hatch_rows. Rust transports every field
  of the existing Value as typed events in enumeration order. K indexes
  it, selects the field, validates names and platforms, finds duplicates,
  orders rows and renders errors. Both typed arenas die on return. Read
  published triples as byte offset in the input, byte length and mask.
  A short output returns -4 for triples or -1 for message or detail.
  Retry with a larger loan. A public error of n bytes returns -10-n.
  `cli_native_words` remains the compact field reader for JSON callers.
* `cli_app_text` decides the depth-first source walk. Start with three
  zero words and no reply. Operations 1 through 6 request open, next,
  is_dir, read, close and output respectively. Zero finishes. Reply
  with 1 for success and 0 for absence or failure. For next, 2 means
  an errored entry to skip. Pass the entry name with the is_dir reply
  and bytes with a successful read. K validates UTF-8 and supplies the
  final separator even after an unreadable file. Rust retains OS handles
  and copies K's requested output prefix into the return String.
* `cli_slot_declaration` reads a located declaration, validates the class
  and identifies the native object. Keep its tape pinned. `cli_native_slot`
  owns the watch prefix, choice, progress, retry and cancellation.
  `cli_slot_row`, `cli_slot_selection` and `cli_bound_row` build shared
  records with IDs on the same lease.
* `cli_bound` checks an ordered array of located candidates. Pass the
  direct count before carried candidates. `cli_plan_packages` maps the
  target. `cli_implementation_imports` decides whether to swap.
  `cli_write_desktop_packages` checks whether a write is needed.
* `cli_rust_hatches` and `cli_rust_packages` render complete source bytes.
  Each UTF-8 field has a little-endian u32 byte length. For hatches,
  pass the word count and ordered words followed by sorted paths. Zero
  output means no file. For packages, repeat extension, path and class.
  Discard the entire attempt on any negative result.

The host still supplies located declarations, ordered path and export
results, OS errors, path rendering and watches. Rust retains package
discovery, outer errors, plan edits, view and word checks, entry point
selection, desktop installation, Android reach, permissions, derivation,
hatch directory selection and file publication. Rust also parses the window fixtures,
runs the compiler and executes actions. K replays the command type checks
and shortcut findings using Types and Analyze. See [NOTES.md](NOTES.md)
for the missing providers and [research.md](research.md) for limitations.

## Reproduction

Use the environment in [PORTING.md](../../../PORTING.md). Run
`./check.sh --group` for differential, Lean, Wasm and mutation checks.
The default `./check.sh` also runs stock and adapted Cargo suites, including
the exact-agent-mcp dependent and separate dataset and window selections.
It writes [evidence.json](evidence.json) even on failure. The comparison
rejects new failing names, lost verdicts, extra failed targets and new
aborts. A failing adapted suite cannot establish rung 3.

Run `./check.sh bench` for platform lookup and `./check.sh sections`
for the four paired measurements. With the same environment and
`RUST_TREE` set, `python3 oracle/walk_bench.py` compares 64 physical
source walks per column and `python3 repro/check.py` exercises the
remaining provider boundaries. See [repro](repro/) and [NOTES.md](NOTES.md).

The two runtime shims have 123 Rust lines. Their installer and control
generator have 52 Python lines. The oracle and benchmarks use 732 Rust,
639 Python and 204 K template lines excluding shared runners, generated
code, reproducers and 829 vendored Rust transport lines. None count as
ported lines.
