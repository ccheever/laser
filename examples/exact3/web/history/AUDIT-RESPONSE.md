# History audit response

The implementation change is in route_instances.lsrk. The other findings
required new Rust inputs, stronger comparison checks and portable tooling.
The full gate and the WebAssembly-only audit have separate evidence.

## F1 · Settings accept only unowned persisted slots

The probe in oracle/plan_cases.rs changes the same label slot through
all four combinations of persistence and ownership. It calls Rust
Settings::read with five legacy key forms for each. The committed rows
include both a valid unowned persisted reference and the owned rejection.
The generated comparison also varies the namespace and the named slot.
Only flag 1 produced any successes. The exact m2 edit now fails the
settings_read tests in oracle/faults.py.

## F2 · A modal site can be outside a route pane

The same probe starts with a compiled declared-split fixture. It varies
navigation key, back and presentation presence over all eight masks,
four presentation spellings and ten widths. The Rust rows for modal
sites include both values of pane and check ownership byte 5 in each.
The m4 edit fails the split_site tests.

## F3 · Use the original Rust site decisions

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

## F4 · Empty token replacement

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

## F5 · Audit without a native linker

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

## F6 · Identify the routing helper

The provider of vendor/web/routing_bytes.lsrk is ../routing/bytes.lsrk.
The basename changes to keep the local bytes.lsrk. oracle/check.py
compares the bytes before compiling and records both paths and the
digest in rung1.providers. It also checks the sanitizer, two contract
copies and every imported base file against the latest snapshot.

## Wider sample and remaining test coverage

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
