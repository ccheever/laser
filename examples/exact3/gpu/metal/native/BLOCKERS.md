# Remaining Apple operations

Run from the Metal crate root with RUST_TREE set.

```sh
cd "$RUST_TREE/gpu"
grep -nE 'Command::new|cc::Build|SDKROOT|xcrun' metal/build.rs
grep -nE 'Block|autoreleasepool|objc_|performSelector|MTLCommandBuffer' metal/src/ffi.rs metal/src/ffi/present.rs
grep -nE 'ProtocolObject|setBuffer_|dispatchThreadgroups|setBytes_' metal/src/ffi/{compute,encode}.rs
grep -nE 'host_tests|--ignored' metal/tests/pacing.rs
cargo test --offline --locked -p exact-gpu-metal --test public_api --test no_translator
```

The compiler and SDK commands, installed-header inspection, fixture
bake, Cargo dependency audit and Objective-C layer doubles remain
platform operations. The last two tests inspect source or artifacts
without calling a production Metal device. The layer doubles run from
the opt-in main-thread window suite. The callback and encoder paths
still require native blocks, retained objects and a thread-affine
release protocol. See ../NEEDS.md for the shared device payloads.
Use the lane BLOCKERS.md retained-object example to reproduce why
these handles cannot be directly imported as K objects.
