# Additional grid placement checks

Run these commands from the place directory with the environment of
[the group runner](../../check.sh). Set RUST_TREE to the pinned Rust
tree. Use a scratch TMPDIR and CARGO_TARGET_DIR. Python writes evidence
beside these scripts. All Rust instrumentation, bindings, overlays and
patched sources are built in scratch.

```sh
python3 oracle/stock/check_stock.py
python3 oracle/stock/retire.py --patch --integrate
python3 oracle/stock/mutations.py
```

The first command runs all 65 unmodified grid tests against the reference
in a fresh copy. Probes record the actual placement, repeat and positioned
edge inputs, using separate cursors and plans to drive the stock methods.
The driver checks the sorted distinct records against
[vectors.txt.gz](vectors.txt.gz) byte for byte. It reuses the group's
K replay code, including every charged phase, both bounds and all
published items, keys and coverage deltas. An extra explicit track count
in each line record replaces the targeted suite's constant width. Node
calls each Wasm case in one module, including the original targeted
vectors and allocation refusals. The Wasm calls use private arenas for
one trace each. They do not export a persistent session.

The second command checks the proposed [retirement patch](retirement.patch)
on a disposable copy. It checks the original K owner hash before applying
the zero-context K hunks. Two 36-child trees stop after every possible
prefix, including publication. The test drops the placement objects
before draining each queue one step at a time. It checks terminal results
and queue lengths, plus early release, short loans, double retirement
and use after retirement. The optional integration run uses a fresh Cargo
target and verifies the patched method occurs in the staged Rust source.
See [retirement.json](retirement.json).

To reproduce the open failure on the integrated owner, run
`python3 oracle/stock/retire.py` without the patch. It exits unsuccessfully
on the mismatch. The ordinary place check and the stock replay use the
unchanged production K files.

All additional code is scaffolding. Rust observers occupy 287 lines,
the queue comparison 142, the Node runner 13 and the Python drivers
221. The patch is separate from the production source inventory.
