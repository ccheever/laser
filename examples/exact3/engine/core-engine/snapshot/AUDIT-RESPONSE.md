# Snapshot audit response

The reviewer found six surviving changes and three expensive input
shapes. The original implementation agreed on the reviewed answers.
The default check reproduces each change individually and requires a
failing K test. It compares stock Rust vectors with native, sanitizer,
Pilot and Wasm results. The independent generated comparisons use the
release native ABI.

| Finding | Change | Regression check |
| --- | --- | --- |
| F1, decimal lengths | Added lengths 9, 10, 16 and 20, signed and padded decimal, short and long payloads, UTF-8 splits and overflow. | The stock result for `:10:s:abcdefgh` contains the quoted key. The radix-16 change must fail. |
| F2, final arm | Added an unsorted final arm with two equal orders, another bucket and an empty arm. | `test_ce_snapshot_last_arm_and_each` requires the full permutation. Removing the final bucket fails. |
| F3, cache identity | Added stock programs sharing offset zero with lengths 1, 2 and 4, then repeated in reverse order. | `test_ce_snapshot_length_collision` also puts lengths 1 and 5 in the same probe sequence. Dropping length must fail even in the hashed directory. |
| F4, handler and operands | Recover the dispatch tag and roster from the Rust step PC. Compare the Rust function pointer with the selected handler before storing the dispatch word. Record PC and both halves of the operand. | The find, uncached and cached replays check both 64-bit words per step. Changing the synthetic Return to Pop fails. Inputs include Call and a number with nonzero upper bits. |
| F5, competing Each regions | Added a carrier and two eligible regions under one parent. The first eligible region sorts after the second. | `test_ce_snapshot_last_arm_and_each` requires the first in plan order. Both unconditional replacement and never recording a region fail. |
| F6, exhausted counter | Begin and acknowledge attempt 4294967294. At 4294967295 refuse a due request without changing the last operation, and finish normally for a future deadline. | `test_ce_snapshot_attempt_limit` fails when the exhaustion guard is removed. |
| F7, growth | Sort buckets above 16 entries by heap with original row position breaking ties. Walk the derive graph with saved continuation PCs. Hash program slices and keep dense step handles. | `oracle/generated.rs::stress` checks all 200,000 descending children, a 20,000-link chain and cycle, 50,000 unique inserts and the reverse lookups. Timings are measured on each run. |

## Other controls

* The default check builds a version of each part in which every ABI
  entry returns immediately. The replay must fail. At rung 2 the
  replay calls K directly. This control makes no claim about every
  path through the partial integrated engine.
* The deterministic generator calls the pinned Rust helpers, bytecode
  lowerer and private index readers. It exercises both row-key calls,
  uncached and cached lowering, constant analysis, find detection,
  program indexing, viewport recognition and construction, and
  resource selection. It checks a million inputs per entry point.
  Invalid Rust strings are handled at UTF-8 admission. The resource
  inputs include invalid wire bytes, control characters, option depth,
  records and lists. The step comparison includes error text.
* The comparison driver grows the row-key output on capacity status.
  The first driver version used a fixed estimate and hit that status
  on the subnormal number 5e-324. The existing adapter already retried.
* The vendored text and JSON files match base snapshot 006. The check
  compares both against the newest snapshot. The generator and
  adapter take their paths from the environment. The K build needs
  no Rust source. The replay checks argument counts explicitly for
  Python 3.9 compatibility.
* The parent ledger no longer duplicates these five rows. Builder and
  the main module remain partial. The adapter now calls K to resolve
  the nearest component slot, committed slots, local overlays and
  root overrides. K now selects the derive cache and fallback program,
  and lowers programs for foreign plans too. Rust still performs expression evaluation, route
  launch, initializers, property conversion and tree updates.
