# History audit response

## Round 2 (audit of 549c1a092f, answered on compiler 3214567e)

Every finding now has a check that fails without its fix. Each
mutation the audit showed surviving now has a test or vector that
refuses it. So does every condition survivor found in the exhaustive
sweeps of nine files, which are complete. On compiler 3214567e the
full `./check.sh` passed every stage at commit 3566f410cf. The last
full run, with the final vectors, passed every stage but the
comparison: the linked web suite failed the intermittent matrix test
once and stock did not (see the 12-15 lessons). Its counts are in the
committed evidence.json. The kmutate seed-7 sample was taken again for
all 24 files on that compiler.

### F1 · Stale vendored sanitizer

Commit 800954054c copied the sanitizer, both routing helpers and base
snapshot 007 again. Every mode of `check.sh` begins in `stage()`. It
compares each vendored provider copy with its provider and each
vendored base file with the newest snapshot, byte for byte, and prints
the match. A stale copy stops the check within a second.
STALE-BASE.tsv lists nothing for this directory.

### F2 · The ancestor walk of instance_depths

The two plans in the audit are Rust vectors now. A slot owned by an
`each` arm has depth 1 and a nested pair has depth 2.
oracle/boundaries.rs runs the original walk of route_instances.rs,
extracted at check time, on chains of up to 129 regions. It also runs
the whole depth loop on 48 seeded plans with kept and framed slots
(65 instance_depths vectors in all). The audit's m2 edit is in
oracle/faults.py and is refused. test_web_instance_depths_9300 pins
the arm-row guards. The exhaustive condition sweep of
route_instances.lsrk refused 101 of 104 edits. Two are equivalent with
reasons, and one is the empty-needle loop, which never terminates.

### F3 · The split-pair sum

The style block of route_split.rs is extracted at check time and run
on width pairs (1,1), (2^32-2,1), (2^32-1,1), (2^32-1,2),
(2^32-1,2^32-1) and (1,2^32-1). The audit's m1 edit is refused.
Such widths come from source: contract/lower/src/routes.rs reads
`width=` with `n as u32`, which saturates.

Rust's answer depends on the build. Release Rust wraps, and Rust
with overflow-checks, the profile of the stock `cargo test`, panics
with "attempt to add with overflow". K now takes the setting as an
input. With bit 1 of the selected word set, K refuses the overflowing
pair with -5 at any destination size. The adapter then performs an
overflowing add itself and so panics or wraps under its own build. In
the wrapping case it calls K again without the bit. The check builds
the harvest binary twice. oracle/vectors.tsv holds release answers and
oracle/checked.tsv holds the answers of Rust built with
`-C overflow-checks=on`: four panics recorded as -5 with their message,
and two answers equal to the release ones. test_web_split_style_9500
checks -5 with a 4096-byte destination and that the bit changes
nothing else.

### F4 · Inputs of 2^32 bytes or more

The writers that take a script, source or root text stream it through
K above 8 MiB. `web_history_part` (wide.lsrk) serves persist_commit,
persist_init, fragment_href and tab_emit. `web_script_part`
(script_parts.lsrk) serves code_replace, kept_wire, instance_edit and
keep_wire. K makes every decision and the adapter copies the ranges it
selects. oracle/wide.rs runs the audit's input and the other forms at
2^32 + n bytes against Rust: persist_commit with 4,294,967,315 bytes in and 4,294,967,329
out, code_replace, code_replace with an empty needle, and kept_wire
accepted and refused all match. oracle/generated.rs compares
both protocols with Rust on a million inputs at part sizes from 32 to
104 bytes. oracle/extra.lsrk streams every Rust answer through the
part protocol at three part sizes inside K. The adapter grows a short
destination up to u32::MAX, never to 2^32 (WORKAROUNDS, 2026-12-15
item 3).

An empty needle is streamed too. The scanner takes 256 for its first
byte and stops at the first unquoted byte, where Rust never returns and
the adapter refuses as the whole-buffer writer does. A source quoted
throughout is copied, and wide.rs compares one of 2^32 + 2 bytes with
Rust. test_web_script_part_9500 pins the scanner in this mode.

One limit remains. The writers whose data is plan strings (route,
parameter and field names) are not streamed. Their data is read from a
plan string pool with u32 offsets (plan/src/pool.rs) [inferred: such
data stays below 2^32 bytes unless one name is repeated past it].

### F6 · Link windows and router gating

window_enabled has Rust vectors for the targets `_exact_auto`,
`_exact_new`, `_exact_reuse`, `_exact_ne`, `_exact_newx`, `_blank` and
the empty string, each with and without a router. The audit's m8, m9
and m10 edits are in oracle/faults.py and are refused. The probe now
also runs the routing conformance app of route_conformance.rs (route
guards and two identity queries) and the multi-window app. Each runs
in seven variants: unchanged, without guards, with route names that
need inline-script escaping, with policy rows reversed, repeated and
past the route table, with identity queries on two routes plus rows
that are only a query or only an identity, with parameter rows
reversed, and without a router. Each variant is run with seven origins
and with and without an app id. That gives 93 more window_emit
answers from Rust. The condition sweep of route_window.lsrk refused
177 of 183 edits. Four are equivalent with reasons. The other two
make the policy map repeat a key forever, so they time out.

### F5 · Native arms

`laser test` links on this machine, so `./check.sh` ran the optimized,
ASan/UBSan and pilot arms: 7,547 tests passed in each. `./check.sh
wasm-audit` remains for hosts without a native linker.

### Steer items

* **kmutate on every implementation file.** The seed-7 sample ran on
  all 24 files on compiler 3214567e: 159 refused and 3 equivalent, the same on native and wasm32.
Its first full run found four survivors in route_split.lsrk, the file
the overflow change edited. Three now fail on new Rust vectors: an
authored inert binding, container units, and a zero minimum width set
on the compiled row, because source refuses one. The fourth is
equivalent. In addition, every
  condition fault kmutate generates was tried in the eight files whose
  K or tests changed in this round (sweep-1.tsv). After the new tests:
  1,110 refused, 40 equivalent with a reason in mutation-survivors.tsv,
  5 timeouts (mutants that loop) and no survivor. The ninth file,
  settings_shape.lsrk, then ran its 326 faults in passes of 40: 320
  refused, 4 equivalent and 2 timeouts. Across the nine files: 1,434
  refused, 44 equivalent, 6 timeouts and no survivor. The survivors
  found on the way led to the tests and vectors below, or to a line in
  mutation-survivors.tsv:
  * bytes.lsrk: test_web_history_bytes_9500 and _9501 cover quoting at
    position 0, short destinations, `</script>` outside inline scripts,
    span bounds and digests at negative positions.
  * route_instance_plan.lsrk and route_instances.lsrk: unknown edit
    operations, excess handler counts and arm rows
    (test_web_instance_edit_9100, _plan_9100, _depths_9300).
  * route_window.lsrk: the window probe above, test_web_window_emit_9500
    (policy and parameter counts that overflow the word list, an origin
    past the data) and _9501 (a parameter row naming route m[0]).
  * tab_keys.lsrk: three tab fixtures from Rust (a list whose role is
    conditional, so the walk reaches the root; an always-list inside a
    list; a keyed button; a list inside the last arm), plus
    test_web_tab_select_9500 and test_web_tab_guards_9500.
  * settings_shape.lsrk: Rust versions given as a digit string, as 10,
    as 42949672950 and as u64::MAX, a two-field Slot array and a Debug
    string with CR and backslash (oracle/shape.rs, 42 vectors), plus
    test_web_settings_shape_9500 to _9503 for words the adapter never
    sends: too few words, a tag past 7, a scalar with children, a
    missing or dangling member, a stray row, a non-string key, a
    container end past the words, a span outside the data, a version
    span that is not decimal or overflows u64, and container spans
    that must be ignored. Three edits are equivalent (line 56, and
    the depth bound at line 116 that six container kinds cannot reach).
* **check.sh from any checkout.** No path in check.sh or the scripts
  it calls names a lane. Tools and trees come from LASER,
  LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE.
  The generated K, Unicode data and vectors are committed.
* **coverage.csv** keeps eleven rows at complete, rung 2. Each row's
  note says what changed in this round and what remains.

### WORKAROUNDS, The Rust side

* R9: 56 early-return controls, one per exported entry plus
  the part-wise writer loop and the code_replace scanner, each refused.
  No rung-2 stage reads an adapter answer. The vectors, tests and
  generated runs call K and compare with Rust bodies, so an adapter
  returning Rust's answer cannot pass them. The linked suites (rung 3,
  not claimed) are the only consumers of the adapter's answers.
* R10: the adapter has no serde derive. web_settings passes the parsed
  Value tree, and K does the typed decode and every diagnostic.
* R11: generated comparisons with Rust: eight entries times one million (seed
  4144422545), a million part-wise cases, three plan entries times one
  million (seed 2823864105) and a million settings shapes (seed
  2876555540), refusals and diagnostics included.
* R12: K answers where Rust answers, apart from the plan-string limit
  under F4. Rust's panic on the split sum is a recorded result. Counts the
  check asserts are taken from the run.
* R13: all eight vendored base files equal snapshot 007, byte for byte.

### The 2026-12-15 lessons

* Each cached mutation result names its inputs: the hash covers the
  mutated file, every group and vendored K file, the lead's types, the
  vectors, refusals, checked answers, edges, tests and the compiler pin.
* The check can pass where the stock suites fail. The linked suites
  must fail exactly the tests stock fails, by name, with equal counts.
  Different failure text in a test failing on both is reported and not
  gated. In three full runs on 3214567e the routes package failed the
  same 5 tests as stock each time. The web package failed the same 46
  in one run. In the other two it also failed the matrix test
  `every_mechanism_and_pair_publishes`. Rerun alone it failed 3 of 19
  linked runs and 0 of 19 stock runs. Stock has failed the same
  assertion elsewhere (2 of 6 in round 1, once more on 2026-12-15), but
  not in these reruns, so the gate reported a difference both times
  and the last check fails. BLOCKERS.md records it.
* Sweeps run at most 40 new faults per file and pass, on two jobs,
  refusing with the cheapest stage (the file's reaching tests on
  wasm32). sweep-1.json records the hash and pin per file, and the
  check compares them instead of sweeping again. Only settings_shape's
  hash is current. The other eight records predate the final vectors
  and tests, and route_split and script_parts changed after their
  first rows. Their refusals were carried forward, not rerun.

## Round 1

The implementation change is in route_instances.lsrk. The other findings
required new Rust inputs, stronger comparison checks and portable tooling.
The full gate and the WebAssembly-only audit have separate evidence.

### F1 · Settings accept only unowned persisted slots

The probe in oracle/plan_cases.rs changes the same label slot through
all four combinations of persistence and ownership. It calls Rust
Settings::read with five legacy key forms for each. The committed rows
include both a valid unowned persisted reference and the owned rejection.
The generated comparison also varies the namespace and the named slot.
Only flag 1 produced any successes. The exact m2 edit now fails the
settings_read tests in oracle/faults.py.

### F2 · A modal site can be outside a route pane

The same probe starts with a compiled declared-split fixture. It varies
navigation key, back and presentation presence over all eight masks,
four presentation spellings and ten widths. The Rust rows for modal
sites include both values of pane and check ownership byte 5 in each.
The m4 edit fails the split_site tests.

### F3 · Use the original Rust site decisions

oracle/plan_generated.rs runs inside a scratch Rust test module. Its
site_row helper in oracle/plan_cases.rs calls pane, is_placeholder,
modal, owns_modal_presentation, owns_property for both properties and
width. It compares the entire output with the K library, including the
eight width bytes. The million generated sites include 93,435 modal
sites outside panes and 31,378 inside. The same run compares one
million settings reads and one million persistence selections. The
separate malformed UTF-8 inputs use Rust str validation before any
plan construction. Run `./check.sh generated` or see rung2.plan_cases
in evidence.json.

### F4 · Empty token replacement

I committed the Rust examples and the refusal first in ae882bd0d.
Against that revision, the WebAssembly runner stopped at the new
empty-source vector with this output.

```text
AssertionError [ERR_ASSERTION]: route_instances 393
-3 !== 0
```

Commit 1c76721fd checks for non-progress after handling quoted spans.
With an empty source, empty needle and replacement space, the result
is empty. A quoted-only source is copied, including an unterminated
quote. At an unquoted byte on a non-empty source Rust loops on the
empty needle. K refuses with -3. The abc example is a separate
oracle/refusals.tsv case, never passed to the hanging Rust path. Both
replay mechanisms check that exact status. A targeted edit returning
zero instead fails. README.md and coverage.csv record the distinction.

### F5 · Audit without a native linker

`./check.sh wasm-audit` builds the committed K without RUST_TREE.
It replays 1,491 Rust answers and the explicit refusal through the ABI.
It also exports all 1,526 K test bodies and requires every export to
return true. It includes the 42 targeted edits and kmutate across all
22 implementations. See wasm-audit.json and mutation-wasm.tsv.
`./check.sh` and `./check.sh differential` still require the optimized
native, ASan/UBSan and pilot arms. Neither command silently switches
to WebAssembly. All six reviewer edits are in oracle/faults.py.
I also ran the replay from a clean git archive containing the history
group, its K providers and snapshot 006. With LANE_ROOT and RUST_TREE
unset, all 1,526 tests passed in each arm and the ABI replay passed.

### F6 · Identify the routing helper

The provider of vendor/web/routing_bytes.lsrk is ../routing/bytes.lsrk.
The basename changes to keep the local bytes.lsrk. oracle/check.py
compares the bytes before compiling and records both paths and the
digest in rung1.providers. It also checks the sanitizer, two contract
copies and every imported base file against the latest snapshot.

### Wider sample and remaining test coverage

The seed-7 kmutate pass tests 150 edits. It joins the changed source
with its transitive helpers in the copied directory and runs all
matching committed tests. The expanded survey initially left 19 edits
alive. New tests cover stack arity, flag and header bounds, replacement
capacity, cached types, duplicate declarations, component paths,
frame depth, scroll-client eligibility, split media ordering and blank
widths. mutation-survivors.tsv explains the equivalent edits by exact
site. This is a sample of the possible edits.

The linked Rust tests still use sibling services. The history algorithms
and scratch state are in K. No source row depends on a Rust-owned
history callback or fallback. The remaining untouched row is the routed
browser differential. The check compares publication files against
stock Rust and checks the engine answers separately. Only a browser
can supply the missing observations. See REPORT.md and BLOCKERS.md
for the integration failures and the Playwright reproducer.
