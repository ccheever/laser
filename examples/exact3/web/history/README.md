# Static web history

The history group implements eleven Rust source modules. The other web
groups own the compiled plan, view evaluation, projection, event admission,
resource operations, binding scopes and publication. The Rust integration
harness calls those siblings in the pinned tree. Each history operation
borrows their results for one synchronous call.

## Interface and ownership

Each name in the middle column has the prefix `web_`. For instance,
`web_web_keep_emit` writes the resource cache runtime. The table includes
crate-visible items, members of returned structs and shared constants.
Private helpers use `web_history_`.

| Rust module and items | K exports | K responsibility |
|---|---|---|
| route_moves · stores_live | stores_live | Compute operand origins and reconcile branch stacks |
| route_fragments · fragment_link, fragment_href | fragment_link, fragment_href | Follow the value graph through locals, slots, derives and action access sets. Use the sanitizer's anchor check and wrapper |
| route_instances · instances | instance_depths, instance_plan, instance_edit, route_instances | Compute depths, schedule sibling calls, edit tokens outside quoted literals, wrap handlers and assemble head, tail and view changes |
| route_kept · InstanceSlots, ordinary, select, keeps, kept_depth | kept_paths, kept_frame, kept_type, kept_keys, kept_select | Walk component uses, check route guards, identify ambiguous keys, compute type digests and choose retained state |
| route_kept · build_note, scope_key, session | kept_note, kept_scope, kept_session | Select and write the warning, serialize the route and slot key, hash it and specialize the session |
| route_kept · instances, wire | route_kept_emit, kept_wire | Specialize the runtime and bounds checks. Require exactly one commit hook |
| route_scroll · entries, entry_tabs, entry_frame, frame, entry_depth | scroll_frames, scroll_scope, scroll_mount | Classify decoded projections, resolve tab ownership and compute lexical depth |
| route_scroll · private_paths, path_rules, private_pattern, enabled | scroll_frames, scroll_enabled | Use the sibling's sensitive-field fact, classify repetitions and produce exclusions |
| route_scroll · wire_mount, RETRY_IDENTITY, SCROLL_RUNTIME, scroll_kinds, dom_parent, scroll_selector, scroll_session | scroll_mount, scroll_kinds, scroll_tree, scroll_scope, scroll_selector, route_scroll_emit | Walk node and arm parents, choose scrollers and compose mount, retry and session code |
| route_scroll · back_or_select, client, scalar_session | scroll_client | Classify action and resource facts |
| route_split · pane, literal_value, default_binding, browser_default, width, is_placeholder, push_placeholder_attr | split_property, split_site | Check literal opcodes, specialize attributes and parse widths |
| route_split · selected, active, has_resizable, unwitnessed | split_policy, split_witness | Choose activation and request each needed projection boot. Return the earliest bad visit or first missing site |
| route_split · owns_property, modal, owns_modal_presentation, has_route_modal, MODAL_ESCAPE_JS, append_cold_modal_attrs | split_site, split_policy, split_property | Apply ownership rules, write modal attributes and escape handler |
| route_split · selected_stack, cold_decl_split_info, cold_root, cold_modal, stack_root | split_stack, split_columns, split_modal | Select a borrowed list by index, format visit keys, assign columns, and request location facts |
| route_split · style_for, runtime_for | split_style, route_split_emit | Generate breakpoints, CSS, pane keys and JavaScript |
| route_window · app_id_hash, has_link_window, enabled, runtime | window_hash, window_enabled, window_emit | Hash deployment identity, select window behavior and emit script |
| tab_keys · Selection, enabled, authored, select, select_arms, applies | tab_guards, tab_select | Request constant subjects, choose unselected When arms, classify roles and keyboard ancestry |
| tab_keys · emit, idempotent_inline_install | tab_emit, tab_install | Emit document, shadow and lazy keyboard listeners |
| web_keep · eligible_indices, plan_digest12, wire_runtime, runtime | keep_indices, keep_digest, keep_wire, web_keep_emit | Filter fetch headers, hash the sibling's encoded plan, install the cache runtime and update request hooks |
| web_persist · eligible_slots, has_persisted_slots, wrap_init, wire_commit, runtime | persist_slots, persist_init, persist_commit, persist_emit | Select roots, generate decoders, wrap initialization and save once at acceptance |
| web_settings · Settings, slots, Slot, read, runtime | settings_shape, settings_read, persist_emit | Decode Settings, Slot and Legacy, validate named roots, emit stable and legacy keys, and report errors |

## Calling convention

Each exported writer accepts a word slice, a byte slice and an exclusive
byte destination. A nonnegative result gives the initialized prefix length.
Discard the draft on a negative result. Retry with more capacity on -1.
Invalid text returns -2 and malformed metadata can return -3. A tagged
Rust Result uses 0 for success and 1 for a diagnostic. K owns scratch
arenas and tables. Words refer to byte offsets, counts, indices and tags.
The manifest input is the original parsed Value tree. The adapter forwards
each scalar and its type before K examines any Settings field. Browser state
belongs to the emitted program on its mount.

In code_replace an empty source and empty needle produce an empty
string. On a non-empty source K refuses an empty needle with -3 where
Rust does not terminate. This happens at the first unquoted byte.
An entirely quoted string is copied as in Rust. The nonterminating
case is a documented ABI refusal in oracle/refusals.tsv and is never
sent to the Rust reference. Above 8 MiB the part-wise scanner below
takes 256 as the first byte of an empty needle. It stops at the first
unquoted byte, where the adapter refuses as the whole-buffer writer
does, and a source quoted throughout is copied. oracle/wide.rs compares
such a source of 2^32 + 2 bytes with Rust.

route_split.rs adds a parent and a child split width as u32. Release
Rust wraps the sum and Rust built with overflow-checks panics. Bit 1
of the selected word of split_style asks K to refuse such a sum with
-5 at any destination size. The adapter sets it, and on -5 performs
an overflowing u32 add of its own, which panics with Rust's message or
wraps by the build's own setting. In the wrapping case it asks again
without the bit, and K writes the wrapped sum. The check harvests the
answers of both settings. `oracle/vectors.tsv` holds release Rust and
`oracle/checked.tsv` holds Rust built with `-C overflow-checks=on`,
where each panic is recorded as -5 with its message.

A K slice length is a u32, so no single call can take a script of
2^32 bytes or more, where Rust still answers. The adapter grows a short
destination up to u32::MAX bytes, never to 2^32. Above 8 MiB the adapter
streams the text through two part-wise entries instead.
`web_history_part` (wide.lsrk) writes persist_commit, persist_init,
fragment_href and tab_emit one part at a time. It returns the bytes it
consumed and a carry word, and holds back any match or UTF-8 scalar
that may straddle the next part. `web_script_part` (script_parts.lsrk)
serves code_replace, kept_wire, instance_edit and keep_wire. It scans
for the next candidate with the quote, escape and identifier state in
the carry. It verifies the key one scalar-aligned piece at a time,
emits the hook diagnostic in pieces and lists the ordered literal
passes for each edit. K makes every comparison and decision. The
adapter only copies the ranges K selects. `oracle/wide.rs` runs all
four forms on inputs of 2^32 + n bytes and compares each with Rust.
`oracle/generated.rs` compares them with Rust on a million inputs at
part sizes of 32 to 104 bytes. In K, `oracle/extra.lsrk` streams every
Rust answer of the first four writers through the part protocol at
three part sizes.

The caller holds sibling resources across requests. For example,
instance_plan returns ordered five-byte operations for view, expression,
scope and template calls. The adapter forwards each operation, stopping on
the first error. split_witness consumes completed document observations and
requests the next boot only if sites remain. K owns the decision to continue.
The Rust harness still provides the plan and bytecode reader, runtime
snapshot, route and event helpers, source ranges, and typed return objects.

The standalone build stages the latest shared base snapshot and unchanged
sanitizer and routing helpers. The check compares vendor/web/routing_bytes.lsrk
with ../routing/bytes.lsrk. The local name avoids a collision with this
group’s bytes.lsrk. It also compares the three copies from sanitize. A joined web build resolves imports already
declared by sibling groups. See [NOTES.md](NOTES.md) for their interfaces
and [coverage.csv](coverage.csv) for the evidence level of each file.

## Reproduction

Supply LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
RUST_TREE, EXACT3_PIN, K_PIN and the Rust toolchain selected by the pin.
Set RUST_TREE explicitly for Rust commands. Use absolute paths for the
tools, scratch directories and source tree. Cargo runs offline and locked.
Node executes WebAssembly, Bun runs the routed-turn fixture generator and
kmutate must be on PATH for the mutation sample. The K sources, including
generated literals and Unicode data, are committed.

* `./check.sh` builds both targets with Lean, compares newly harvested
  answers against the committed vectors, runs the generated and early-return
  checks, replays the vectors and tests mutations. It also builds the lead's
  combined module and runs both unmodified and K-linked web and dependent
  suites. The control, harvest and linked copies have separate build outputs.
  The stock suites fail on this machine. The linked suites must fail
  exactly the tests stock fails, by name, with the same passed, failed
  and ignored counts. A test failing in both with different text is
  reported, not gated. The control also republishes the routed fixtures
  and compares every file and the engine answers with the linked run. A
  failed stage leaves a nonzero exit and diagnostics in the evidence.
* The early-return controls (`oracle/control.py`) build the real
  forwarding code once per entry with that entry returning early, and
  the replay of the committed vectors must fail for each. Besides the
  whole-buffer writer of every exported entry they seed the part-wise
  writer loop (`forward_parts`) and the code_replace scanner
  (`forward_ranges`), which replay the vectors at 32-byte parts.
* `./check.sh differential` reruns the builds, Rust harvesting and
  generated comparisons, adapter bypass check, vector replay and both
  mutation passes in separate scratch space. It writes differential.json.
* `./check.sh replay` needs the K sources and committed vectors only.
  `./check.sh capture` reharvests from Rust. `./check.sh generated` runs
  the seeded differential, Unicode comparison and adapter negative controls.
* `./check.sh seeds` continues a matching saved replay. `./check.sh audit`
  samples six deterministic kmutate edits per implementation, increased
  to twelve each for web_settings, route_split and route_instances. The
  command (`oracle/faults.py --reach FILE`) finds the block the edit
  changed and runs the tests of every entry whose closure holds it. The
  unmodified closure must pass the same tests first. A survivor must
  match an exact justified row in mutation-survivors.tsv. A recorded
  sample is reused only while the hash of its inputs is unchanged: the
  file, every group and vendored K file, the lead's types, the vectors,
  refusals, edges and tests, and the compiler pin.
* `./check.sh sweep [CLASS] [FILE...]` seeds every kmutate fault of one
  class (1 conditions by default) in the named files and records each
  result in `sweep-CLASS.tsv`. It runs on the wasm32 arm, at most 40 new
  faults per file and pass on two jobs. `sweep-CLASS.json` records each
  file's compiler pin and the hash of every input the command reads.
  The full check compares those hashes and does not rerun a sweep.
  `SWEEP_RECHECK=1` retests only the sites that survived last time and
  keeps refused rows, which holds only while vectors and tests are
  appended and never changed.
* `./check.sh edges` regenerates `oracle/edges.tsv` from the committed K.
  For every literal bound that a writer's guards compare a word, the word
  count or the byte count with, it takes one value below the bound, the
  bound and one above it. It also probes truncated word lists and
  invalid UTF-8. Rust has no answer for these adapter encodings, so a
  row pins K's refusal code or only requires an answer. The Rust vectors
  compare the bytes.
* Every vector also requires -1 at each destination length below the
  answer when the answer is at most 600 bytes, and at twelve lengths
  otherwise. `oracle/plan_model.py` adds 160 seeded instance_plan word
  sets. Its branch order is that of `oracle/instances.rs`, and it agrees
  with every Rust instance_plan vector.
* `./check.sh wasm-audit` needs neither a native linker nor RUST_TREE.
  It runs the raw ABI vectors, exports and executes every K test body,
  and reruns the targeted and sampled mutations on wasm32. Its separate
  wasm-audit.json and mutation-wasm.tsv give no native or sanitizer credit.
  The default and differential commands still require all three test arms.
* `./check.sh join` checks embed, sanitize and history. `./check.sh stock`
  and `./check.sh linked` run the two full suites independently.
  `./check.sh focused` restricts the web suite to its library and four test
  targets. Both linked modes also request the ignored routed-turn batch.
  `python3 -B oracle/compare.py` checks the two full runs for changes to
  the failing test set and the normalized failure text.
* `./check.sh bench` alternates seven optimized pairs of 10,000 first
  acceptance insertions. The measurements include process peak RSS.

The oracle includes 1,490 lines of Rust outside the adapter. The adapter
has 1,324 lines of Rust and 113 lines of Python for installing it in the
scratch copy and driving Cargo. The other Python and JavaScript drivers
total 1,458 lines, and oracle/extra.lsrk holds 1,060 lines of K tests. All are excluded from the ported line count. See
[REPORT.md](REPORT.md) and [BLOCKERS.md](BLOCKERS.md) before claiming
integration.
