# Ibex response to the independent audit of 03cc742837

The reviewer verified wire/strings.rs and its five Rust tests on
Linux x86-64. The audit reported no divergent unmodified result or
accepted writer mutation. The writer's K code and vectors are unchanged.
[Coverage](coverage.csv) keeps that one source complete, one test file
replayed, twelve sources partial and seventeen test files without full
replay. [The previous response](AUDIT-PREVIOUS.md) covers an earlier audit.

## F1. Time on a cold worker

The reviewer measured 40 minutes 37 seconds on a loaded host, including
about 17 minutes for the first harvest. Keep the offline locked build,
the full corpus, sanitizers and dependent suite. Each command prints
before launch. A warm Cargo target can be reused. Neither a timeout nor
a rejected test entry counts as a failed mutant. [The entry check](oracle/results.py)
requires the requested path, a completed v2 entry and consistent per-test
and aggregate counts. The directed checks also require an actual failing
case on all three arms.

## F2. Repository check

The full [driver](oracle/run.py) now calls [repository.py](oracle/repository.py)
after adaptation and before publishing evidence. It resolves the Laser
root from its own file and runs `npm run check` there. The repository
object in [evidence.json](evidence.json) contains the command, exit,
summary and whether a deadline required separate runs. In the documented
timeout case all four component commands must succeed. Other nonzero
exits fail the check. Logs stay in the output directory.

## F3. Compare allocation and clamp behavior in the client

[The client harness](oracle/writer_check.py) compiles the pinned writer
and room policy alongside the adapted writer and K room policy.
[The comparisons](oracle/writer_check.rs) run through the native binding.
The gate rebuilds each mutated K library and requires its named test and
diagnostic. Compilation or link failure cannot satisfy either check.

* X1 changes the reservation equality. The test compares bytes, result
  and actual Vec capacity for 36 pairs. It uses 48, 64 and 129 UTF-16
  units, empty and nonempty prefixes, and budgets one below, at and
  one above both the exact and conservative sizes. The changed answer
  fails `reservation_boundary` at 48 units with 149 bytes left.
* X6 reverses the destination clamp. Both public methods now finish
  through the same [commit_text](oracle/adapter/strings.rs) method.
  The test lends this method initialized storage independently of the
  logical limit. Fourteen Latin-1 and UTF-16 pairs put each bound around
  the exact size of 85. Stock gets the tighter bound. The client's fault
  must carry the original caller limit and leave the prefix intact.
  The first failing changed case has a budget of 84 and a loan of 130
  in `destination_clamp`. Ordinary production calls still lend exactly
  the reserved size.

The driver derives the two writer entries from the stock and adapted
signatures. For each it compiles a separate variant that calls K on a
scratch writer and publishes the stock result. A perturbed native tag
must reach the real destination even when the unperturbed bytes agree.
Both variants fail on the discarded answer. See `rung3.writer_adapter`.
The existing reservation, extent, tag, refusal and trap probes remain.

## F4. Trap propagation

The reviewer's under-reservation trap was specific to X4. On a native
trap the adapter rolls back the output and panics with the trap kind.
The four injected trap checks in [publication.rs](oracle/publication.rs)
exercise both bindings and encodings. An ordinary short budget returns
a memory-limit fault. The differential and replay still compare the
unmodified writer to Rust.

## Other partial paths and reproduction

[The profile test](oracle/overflow.rs) forces the provider serial,
retirement count and three engine counters through their maxima.
It compares shipping and adapted outcomes, pending IDs, engine state
and panic messages with overflow checks and debug assertions set in
opposite directions. Typed pending rows now distinguish a live ID zero
from an empty slot. K computes the next meter record before publication.
Rust supplies its build's overflow behavior. The VM and live shape
objects still belong to Rust.

The latest base snapshot is 007. Both files matched it byte for byte.
The gate compares the bytes against the newest snapshot even if an
older release had identical contents. [Reproduction](README.md)
includes a Rust-free build, the integration command, sample provenance
and benchmark commands. [Research](research.md) records the cost and
remaining limits. No row was promoted on a partial comparison.
