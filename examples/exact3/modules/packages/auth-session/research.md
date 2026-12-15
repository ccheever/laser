# auth-session port study

The first slice matches the Rust library on the inputs in oracle/vectors.txt (after the schema line). The test driver compares K with those answers under Pilot, native optimization, forced checks and Wasm. Only a subset of the package runs here. No integration claim yet.

The first oracle attempt selected two builds of serde_json. Cargo examples in a private workspace mirror now resolve dependencies. The archive build accepts functions without proof sites and reports them separately.

## Timing rule

Time seven alternating process pairs after a warmup, then retain both raw times in ns, checksum and process peak RSS. Compare the same public calls under the optimized Cargo host-dev profile, with K compiled at release and including its bindings. The loop in oracle/bench.rs fixes the workload. This is a shared-machine baseline only. RSS includes startup. No adoption or speed claim.

The first URL replay passed 110 of 114 cases. The failures were short prefix comparisons in callback and bracket matching. After adding length guards, all 114 passed. Test inputs include the URL strings from the ignored macOS Swift driver. No Swift runtime was exercised. Real TCP tests ran the unchanged Rust client and local-server dependency against K decisions on accept, reply, retry and release. K computes the byte difference over the full equal-length state. The execution tests do not establish machine-level timing properties.
