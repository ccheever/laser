# Launch readings and device ratchets

This experimental measure group owns parts of three Rust source files.
[Coverage](coverage.csv) separates those behaviors from the test inputs.
Use the shared types from [PLAN.md](../PLAN.md). Public record names below
describe exchange layouts. The scalar ABI passes individual fields and
borrowed windows. It never transfers a host handle through a public record.

| Rust item | K counterpart | State and remaining host responsibility |
|---|---|---|
| launch::ROUNDS, BOUNDARY, PHONE, REFUSED | at_measure_rounds, at_measure_text | K supplies immutable bytes. The Rust-facing API still exposes its compile-time constants. |
| Arm, Arm::name, Arm::product | AtArm, at_measure_text | Core 0 or Current 1. Rust interns returned words. |
| Mark {product, launch, process_start, present_target, ms}, Mark::read | AtMark, at_measure_mark, at_measure_console, at_measure_receive | K scans console JSON, resolves duplicate keys, validates binary64 times and retains the first failure plus a saturated mark count. The direct Value adapter extracts fields and constructs the Rust Mark. |
| Launch {round, arm, asked, mark} | AtLaunch, at_measure_admit, at_measure_series | K fills 22 typed AtLaunch rows with nested marks and checks round, arm, identity, product and time order. The caller lends names until acceptance. |
| schedule | at_schedule | K maps index to packed round and arm. Rust collects pairs for the public Vec. |
| read | at_measure_begin, at_measure_request, at_measure_read, at_measure_accept, at_measure_report | K owns nonce state, progress, request identity, timestamps, credit, refusal and publication. Rust obtains randomness and invokes the synchronous arm callback. |
| statistics, distribution, not_slower | at_statistics, at_measure_distribution, at_not_slower, at_measure_lines_of | K sorts private copies and computes both distributions, differences and verdict. K renders the 15 display lines. Rust projects and materializes JSON. |
| Command, Command::of, verb, template, run | AtLaunchCommand, at_measure_command_of, at_measure_command, at_measure_text, at_measure_template, at_measure_run | K validates arguments and redacts templates. Rust dispatches, reads the environment and builds the pair. |
| Private phone and staging drivers | at_measure_identifier, at_measure_bundle, at_measure_end, at_measure_wait, at_measure_destination, at_measure_put | K selects deadlines, refusal and directory reservation actions. Rust drives pipes, threads, child lifetime, clocks, path traversal and file operations. |
| ratchets::EXECUTABLE_PAGE, BUNDLE_PAGE | at_measure_page | K determines alignment and step. Rust retains public constants. |
| ratchets::check_product | at_measure_limits, at_measure_assess, at_ledger_check, at_ratchets_check_product | K indexes ordered ceilings in an arena, checks symbols and totals, then formats failures and advice. Rust lends live ledger entries and writes stderr. |
| ratchets::check | at_measure_config, at_measure_interim, at_measure_debt, at_measure_scope, at_measure_lines, at_ratchets_check | K checks settings, debt, byte and source thresholds. Rust iterates files, converts public Value fields to framed products and publishes Value and findings. K checks the batch in order. |
| recording::record_device_product (crate only) | at_measure_revise, at_measure_add, at_measure_row, at_measure_record_device_product, at_measure_splice, at_measure_write | K renders and edits rows, renders the change notice, validates the resulting file, checks live bytes and gates the write. Rust obtains bundle attribution, lends event storage and performs IO. |

## Calling convention

A reading borrows 76 private u64 cells. The first nine follow AtJob.
The nonce and three arrays of 22 times follow. Budget one credit per
accepted completion, including the nonce. A pending request cannot be
repeated. Echo the identity before spending credit. An arm completion
ends the caller's loan of the requested name. Treat the synchronous
callback as a single operation. Its internal process and stream resources
still belong to the caller. See [NOTES.md](NOTES.md) for the result tags.

For TOML, lend event storage and a decoded byte buffer. Only a successful
parse can publish its private candidate. On a negative required width,
retry with sufficient space before committing any IO. A trap discards
unpublished data with unknown charge. The ordinary adapter assumes
successful allocation and u32-sized windows. It uses generic diagnostics
on malformed typed TOML. No hardware or shipping changes are included.

## Reproduction

Run `./check.sh` in the sourced lane environment. Set RUST_TREE to the
pinned checkout elsewhere. Supply LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR, EXACT3_PIN and the pinned rustc and kmutate on PATH.
The oracle uses Cargo offline with the original lockfile. Node runs Wasm.
The default verifies the committed answers, runs K, checks fixture readers,
checks mutation hashes, runs seeded differentials, checks every replaced
body against its Rust control and compares stock and linked suites in scratch.
A successful comparison can include the same failures in both suites.
Inspect evidence.json and integration.json for the exact results.

| Mode | Action |
|---|---|
| build | Build just the K library and ABI without Exact3 Rust sources |
| replay | Run the fixed vectors and private K checks, including Wasm |
| harvest | Refresh vectors from Rust and replay them |
| mutate | Verify or regenerate seeded samples using their input hashes |
| integrate | Force fresh stock and linked Cargo runs |
| bench | Compare seven optimized schedule pairs and process peak RSS |

The 14 implementation files contain 1,175 lines before vendors. Scaffolding
includes 927 lines of Rust harness, 489 Rust adapter lines, 1,079 Python
lines, 11 JavaScript lines and 795 K test lines. The integration driver
also injects Rust snippets in scratch. No scaffold or vendored lines
are counted as ported Rust. The catalogue and routine-path probe helpers
are test-only. Their original Rust test bodies use K through a separate
native library. They do not run the standalone archive driver.


On macOS the presentation harness also needs xcrun and the macOS Swift
compiler. It runs the original test's Swift stand-in, compares the
recorded status and stdout for each rule and input, and runs the
corresponding K cases on all four arms. This test-only source stays
outside the lead join. The standalone host drivers still need a selected
engine, a captured image session and prepared release archives. See the
lane BLOCKERS.md and the small files in repro for those boundaries.
