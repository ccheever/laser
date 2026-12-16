# iOS admission

This group owns apple/tool/src/admit.rs. The table fixes the interface for the port. See coverage.csv for the implemented subset.

| Rust item | K counterpart | Owner and lifetime |
| --- | --- | --- |
| IosAdmissionRefusal with key, message, guidance, nodes and binding | AtIosAdmissionRefusal in ../types.lsrk | The job retains ordered refusal rows, text spans, ordered node lists and optional operand indices until the caller takes the result. Absent handles are 0xffffffff. |
| IosAdmissionRefusal::sites | at_ios_admission_refusal_sites | K builds a sorted unique set of node and optional binding pairs. The caller adopts the returned prefix. |
| format_refusal_guidance | at_format_refusal_guidance | K owns the ordered key and hint table and first match. The caller lends UTF-8 and owns the result bytes. |
| admit_ios_plan | at_admit_ios_plan | K starts the full check with links enabled. The caller owns the plan and app directory. |
| check_ios_plan | at_check_ios_plan | K orders provider requests, builds and groups diagnostics and decides when to stop. The caller retains provider data through completion. |
| ios_links (crate) | at_ios_links | K supplies the four link flags. Core link owns emission and lends a failure message. |
| product_refusals (crate) | at_product_refusals | K owns the product-specific ordered message list. |
| bar_menu_nodes (crate) | at_bar_menu_nodes | K owns candidate and accepted node sets for the lifetime of a plan check. |

Admission borrows validated plan tables. A manifest failure ends the check before haptics. The haptics job retains patterns. Only its success or error text crosses back. Selection supplies catalogue rows and link predicates. The adapter owns Rust ABI conversion and releases its borrowed buffers after taking the result.

Run `./check.sh` with the lane environment or set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, EXACT3_PIN and RUST_TREE. The oracle and adapter are scaffolding, excluded from port coverage.

## Calling the group

Join the production sources in `order` after the lead's selection and haptics providers. Keep the frozen `AtIosAdmissionRefusal` declaration in the sibling types module. The standalone build takes the same plan reader and schema declarations from the lead's vendor tree. The group uses base snapshot 007 and verifies the contents of its base files and projected declarations on every build.

The input is a loan from a validated plan. It uses little-endian u32 fields. The first six words give the node count, arm count, router and scene configuration bits, binding offset, binding count and arm offset. Nodes are 28 bytes, bindings are 20 bytes and arm links are 8 bytes. Text and bytecode have length prefixes. The producer guarantees in-range offsets, acyclic parents, valid UTF-8 and sizes representable with the reserved absent handle. See `oracle/adapter/loans.rs` for the exact layout. Do not pass untrusted bytes as a validated plan.

For n nodes lend two n-word workspaces and one of 3n + 10 words. Start with an empty completion log. For the check, admit and product calls, a result at most −256 requests a provider. Negate it, divide by 256 for the operation and use the low byte for its flags. Append the same positive code, byte length and reply bytes and reenter with the same inputs. Each reply stays live until publication. A mismatched request fails. The driver services each operation once. K recomputes its private state on reentry. A result of −1 requests a larger output window and −2 signals failure. A nonnegative value publishes exactly that many bytes. An empty verdict admits the plan. The guidance and site functions have individual size conventions, shown in the adapter.

K owns the checks for controls, roles, time bounds, scoped targets, popovers, header layout, menu actions, presentation bindings, product constraints, link flags, diagnostic ordering, grouping and site deduplication. The provider for manifest reading supplies an error or the typed root keys and object cardinalities. K finds the worlds field and requires a nonempty object. The other jobs supply their own catalogue facts, lowering errors and link output. The linked test uses the selection and haptics adapters and K core-plan readers. Contract parsing, clipboard, sharing, native views, vector lowering, stamp queries, remaining selection calls and UIKit emission can still run Rust from other files. No generated bindings are committed. The bridge materializes Rust return types and owns the boundary buffers. It has no fallback to the original admission implementation during the host suites.

## Reproduction

Use the pinned Rust toolchain with the reference tree in `RUST_TREE`, the two compiler paths in `LASER` and `LASER_LEAN_CHECK`, the pin in `EXACT3_PIN`, a private `LASER_CACHE_DIR` and a private `CARGO_TARGET_DIR`. The full run needs the offline Cargo registry, Node, Python 3, kmutate, Git and the Apple build tools. The lane environment supplies these settings. Only a disposable checkout below the target directory is edited.

* `./check.sh build` verifies the native archive without the Rust source tree.
* `./check.sh replay` replays committed vectors on all three Laser arms and in Node on Wasm.
* `./check.sh bench` compares guidance results and prints paired optimized samples. See `baseline.json` for the raw measurements.
* `./check.sh` also harvests fresh vectors, seeds mutations, builds the joint archive, runs stock and linked tests, repeats the macOS scroll test in isolation, runs its Swift input independently, exercises independent bypasses and writes `evidence.json`. It returns a failure on the known stock ratchet even if the linked results agree. Use `ADMISSION_WORK` to select a new dedicated scratch directory.

The Rust harness contains 212 lines for harvesting and guidance, 62 for timing and 17 for route probes. The Rust adapter contains 156 lines of forwarding and result conversion and 137 lines of projections shared with the oracle. The linked adapter also includes 20 lines of K provider glue. The remaining scaffolding comprises 594 lines of Python and JavaScript, 89 lines of private K checks and the 8-line shell driver. The counts exclude the lead's and other groups' reused adapters, compiler outputs, original tests and snapshots.
