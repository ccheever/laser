# Preflight loan

Run from the Metal crate root with RUST_TREE set.

```sh
grep -nE 'ValidationView|BakedMetalVariant|existing:|self.modules|view.bindings' "$RUST_TREE/gpu/metal/src/validate.rs"
grep -nE '^pub fn .*ValidationView|^pub fn .*BakedMetalVariant|^pub fn gd_inspect' vendor/{device,manifest}/*.lsrk
grep -nE 'checks.draw_(bounds|state)_checked' "$RUST_TREE/gpu/metal/src/invalidation_tests.rs"
```

The device provider offers word-oriented inspection. It has no exported
borrow of the live ValidationView for the Metal visitor into the same
transaction. The manifest lacks persistent reflected-stage loans. The
unmodified seed also reads and restores the Rust cache fields during the
walk. Keeping a second independently validated command graph would
change refusal priority and cache invalidation. K now selects the first or exact
registered variant. Rust still owns the sorted catalogue, payload
lifetimes, command visitor, caches, reflection and binding maps.
These keep validate.rs partial. The catalogue is rebuilt as borrowed
keys on every lookup, so the current scan grows linearly with the
number of registered variants. A persistent index needs to participate
in batch commit, replacement and device recovery.
