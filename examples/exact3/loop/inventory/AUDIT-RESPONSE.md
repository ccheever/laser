# Inventory audit response

The independent review of 31a620780c confirmed the selection helper at
rung 2. It found no result mismatch and all nine reviewer mutants failed.
The review also confirmed six partial files and three replayed test files.

## F1. A Rust-only replacement dropped its own control

I reproduced the missing control. With the generated selection binding
the old instrumenter listed lo_inventory_selection for the adapter and
returned an empty list for the original Rust helper.

The library and build script now have independent required lists in
oracle/controls.py. The lists include a label per step operation. The
instrumenter requires the calls to match the list, then instruments the
required bindings. Only a successful runtime trace can associate a
binding with a public test case. The build script has a separate trace.
For every label the adapter must fail when the call is disabled and when
a successful call returns a corrupted answer. Substituting the stock
case must leave the same corruption unobserved. The direct tracked-path
probe has an inline Rust reference. The build control runs the original
executable. The overlay section of evidence.json lists the requirements,
the cases reached and the refused controls.

The preflight compares the selection adapter and the unmodified stock
helper against the required selection entry before the Cargo harvest.
I also replaced oracle/adapter/selection.rs with the pinned Rust file in
a disposable copy. The normal check exited 1 before compilation.

~~~
AssertionError: K calls missing ['lo_inventory_selection'], unexpected []
~~~

## F2. Incomplete reproduction under load

The first audit follow-up ran from a separate source copy with fresh
build and compiler caches. It used the environment's RUST_TREE and
unset both lane variables. The launcher no longer constructs a Rust
path from a lane. Run bash check.sh build for the native and Wasm
libraries without a Rust source tree. I ran it with RUST_TREE unset.
The committed K includes the Unicode data. The full check also compares
the table against the pinned Rust character implementation.

## F3. Variable byte comparisons

The audit identified ten variable-needle comparisons and found no
miscompare on compiler 3214567e. The whole replay runs on that compiler.
No selection code uses this operation. There are no floating-point APIs
in the group. All five vendored base files matched the newest snapshot
007 byte for byte.

## Coverage ownership

Each of the ten GROUPS.tsv assignments has one inventory row. The
combined check still stops at the lead's duplicate placeholder rows,
including selection_tests.rs. The group may only edit inventory/.
NOTES.md asks the lead to remove the ten placeholders. No dependent of
exact-loop exists in the pinned workspace. Rung 3 remains unclaimed.

## Reproduction commands

With the pinned tools, RUST_TREE, LASER_CACHE_DIR and CARGO_TARGET_DIR
exported, run these from the inventory directory.

```sh
bash check.sh build
bash check.sh
```

The first command stages order, the lead's types and vendored modules.
The second compares a fresh Rust harvest with the committed vectors,
builds and tests the joined program, runs the generated Rust comparisons,
runs the original and adapted test suites and checks each control. It
writes evidence.json only after the named faults are rejected.

## Clean run before further porting

The full command finished in 12m41.837s on Linux. Each of native O3,
ASan/UBSan and Pilot passed 235 tests including 179 harvested vectors.
Lean approved 1,646 checks with 1,370 residual on both targets. Node
replayed 133 Wasm vectors. Each of the six selection fields matched
one million generated updates. The four debug/overflow profiles matched
16 cases each. Stock and adapted Cargo runs each passed 13 library
tests, three CLI tests and the separately invoked ignored repository
test. All 108 named mutations failed and all 27 fixed labels were
reached and rejected both faults. The stock substitution map accounted
for each label.
