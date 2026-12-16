# iOS admission

This group owns apple/tool/src/admit.rs. The table fixes the interface for the port. See coverage.csv for the implemented subset.

| Rust item | K counterpart | Owner and lifetime |
| --- | --- | --- |
| IosAdmissionRefusal with key, message, guidance, nodes and binding | AtIosAdmissionRefusal in ../types.lsrk | The job retains ordered refusal rows, text spans, ordered node lists and optional operand indices until the caller takes the result. Internal absent handles are 0xffffffff. The public sites adapter retains the Option tag even for a present binding at u32::MAX. |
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

Use the pinned Rust toolchain with the reference tree in `RUST_TREE`, the two compiler paths in `LASER` and `LASER_LEAN_CHECK`, the pin in `EXACT3_PIN`, a private `LASER_CACHE_DIR` and a private `CARGO_TARGET_DIR`. The full run needs the offline Cargo registry, Node, Python 3, Git and the Apple build tools. Refreshing a mutation sample also needs kmutate. The lane environment supplies these settings. Only a disposable checkout below the target directory is edited.

* `./check.sh build` verifies the native archive without the Rust source tree.
* `./check.sh replay` replays committed vectors on all three Laser arms and in Node on Wasm.
* `./check.sh bench` compares guidance results and prints paired optimized samples. See `baseline.json` for the raw measurements.
* `./check.sh` also harvests fresh vectors, verifies cached mutations, compares scene observations, builds the joint archive and runs the stock and linked suites. It separately repeats the scroll test and runs its Swift source independently. It checks all seven adapter entries for missing calls and discarded answers, then compares full suite counts, exits and failure names. Matching stock failures remain in `evidence.json`. A comparison failure or an unexplained nonzero exit fails the gate. A match alone cannot earn rung 3. Use `ADMISSION_WORK` to select a new dedicated scratch directory.

## Host boundaries

The sites conversion borrows the original binding presence bit. K returns the ordered, unique node and binding values. Rust materializes the required BTreeSet. For guidance the shim loans UTF-8 parts up to 16 MiB each, with at least 64 bytes of overlap and a NUL-delimited prior key. The harness checks the longest pinned key against the overlap. Each K invocation applies the original priority order. Tests force splits at 96 bytes to cover crossings and precedence without allocating a multi-gigabyte string. The validated plan, provider log and result still require representable u32 offsets. The host harness does not establish behavior outside that ABI.

The three modules under `oracle/observations/` run separately from the production join. They compare typed readings with source expressions extracted from the unmodified Rust tests. They do not acquire a device or manufacture a successful launch. The scene entry reproducer uses the devices group's real simctl poll code. `cases` checks bounded work, `safe_area` computes a marker by bits for all eight input words, and `colour` compares shaded edge bytes and the two literal schema verdicts. The target flag selects the quiet NaN and invalid-operation behavior. Only the current host has native comparison evidence.

For a reduced comparison in the lane, run the following from this directory after sourcing the lane environment.

```sh
export AT_WORK="$CARGO_TARGET_DIR/at_admission"
source ../oracle/environment.sh
python3 -B oracle/observe.py quick cases safe_area colour scene_admission
python3 -B oracle/mutate.py audit
```

To update a changed observation, run `python3 -B oracle/mutate.py cases` with the appropriate stem after its vectors pass. This tries at most 40 faults with two jobs, using just that file's Wasm replay first and its native and Pilot tests on survivors. Production stems write individual replacement records to scratch for review. The nine original production samples retain their original compiler, command, identity and fault rows. The migration verified the original identity and equal joined replay bytes before recording the expanded input manifest. The full check validates the compiler and hashes without resweeping unchanged files.

## Scaffolding

The Rust adapter contains 153 lines of forwarding and result conversion, 27 for guidance loans and 137 for plan and provider projections shared with the oracle. The Rust harness contains 212 lines for harvesting and guidance, 86 for timing, 59 for probes and 160 for the scene comparisons. K scaffolding adds 20 lines of provider glue, 89 of private checks, 53 of scene predicates and 53 of reproducers. The drivers comprise 833 lines of Python and JavaScript and eight lines of shell. Counts exclude generated files, snapshots, vectors, reused adapters and original Rust tests.
