# Remaining display-link work

The delegate must retain the drawable across the SDK callback. The
run loop copies a block to wake an owner on another thread. A mutex,
a condition variable and a synchronous job channel still protect the
native references. Device lookup, timer deadlines and SDK job execution
remain in Rust. The thread and run-loop calls require an Apple host.

From the Metal directory, with RUST_TREE pointing to the Exact3 pin,
inspect the calls and run the owner tests.

```sh
grep -nE 'Condvar|Mutex|wait_timeout|Instant::now|self.layers' "$RUST_TREE/gpu/metal/src/pacing.rs"
grep -nE 'define_class!|perform_block|run_once|sync_channel|\.join\(' "$RUST_TREE/gpu/metal/src/ffi/link.rs"
cd "$RUST_TREE/gpu"
cargo test --offline --locked -p exact-gpu-metal --lib pacing_tests::
cargo test --offline --locked -p exact-gpu-metal --lib pacing_fault_tests::
```

The weak-import availability case compares an Objective-C class with
the platform version and makes no Metal policy call. The separate
tests/pacing.rs executable opens a real window only on explicit opt-in.
Neither file has a whole-file K replay claim.
