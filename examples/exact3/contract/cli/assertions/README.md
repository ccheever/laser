# Contract assertions

This group owns the scenario pass in [PLAN.md](../PLAN.md). The table
specifies the target interface. [Coverage](coverage.csv) records the
implemented subset. Counts follow the lead's inventory (newlines plus
one per file, 4,019 here, or 4,015 with wc -l).

| Rust item | K counterpart | State and lifetime |
|---|---|---|
| assert_scenarios::eval_scenarios | cli_eval_scenarios | Scenario owns wrapper, turn count, snapshots, staged writes, derive cache and first failure per scenario. Read the prior snapshot for the whole turn. Commit only conforming writes and roll back on recomputation failure. |
| route_pages::MAX_STATIC_PAGES_PER_ROUTE | CLI_MAX_STATIC_PAGES_PER_ROUTE | Constant, 4096 |
| route_pages::MAX_STATIC_PAGES_TOTAL | CLI_MAX_STATIC_PAGES_TOTAL | Constant, 16384 |
| route_pages::eval_route_pages | cli_eval_route_pages | Scenario borrows the checked file and lowered plan, reserves paths, charges eligible list lengths even for rejected elements, and publishes either ordered errors or the validated map. |
| vnext::PureAssertScope, new, plan, derive_cache | CliPureAssertScope, cli_assert_scope_new, plan, derive_cache | Shared kind 132. Borrow plan lease. Fresh cache per evaluation, retained only across nested data reads. |
| Scope::slot, derive, executable, cut | cli_assert_slot, cli_assert_derive, cli_assert_executable, cli_assert_cut | Scope gates constant reads and refuses execution and cuts. |
| vnext::format_value | cli_format_value | Caller lends value and destination. K owns cursor and formatting. |
| vnext::assert_err | cli_assert_err | Scenario appends diagnostic and span to its error store. |
| vnext::eval_asserts | cli_eval_asserts | Scenario owns operand evaluation order and ordered failures. |
| vnext::previews_json | cli_previews_json | Scenario borrows syntax and publishes options and components in a fresh document. |
| vnext::why_json | cli_why_json | Scenario owns matches and reader traversal over borrowed syntax and types. |
| vnext::why_path_json | cli_why_path_json | Scenario holds the graph lease through partial recovery and copies matches before release. |

Use shared schema first, then group files in source order, then oracle
tests. No retained slice escapes a call. A short loan permits retry,
malformed input is refused and a trap discards unpublished state with
unknown charge. The caller releases backing storage.

Run ./check.sh with the port environment and RUST_TREE pointing at the
pinned reference. The named benchmark for ./check.sh bench is segment
validation over a fixed mixed corpus. Alternate optimized Rust and K,
record elapsed nanoseconds and peak process RSS, and compare checksums.
Shared-machine samples establish a baseline only.

## First slice

Only cli_validate_segment is active in K. Return values 1–5 distinguish
empty, literal dots, forbidden delimiters, ASCII controls and encoded
dots. Invalid UTF-8 returns 6. The rest of the table still runs in Rust.
The validator imports unchanged base 006 text.lsrk and allocates no heap
storage. Its caller owns the input loan. The private oracle and adapters
are scaffolding and excluded from coverage.
The initial harness has 311 lines of oracle and checks plus 32 adapter lines.
