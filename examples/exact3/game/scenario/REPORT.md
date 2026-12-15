# game-scenario

The branch is lane/game-scenario. The interface, port and harness live in
laser/examples/exact3/game/scenario. This is an experimental partial port.
Whole-crate rung 3 remains blocked.

| Highest rung | Files | Status |
|---|---:|---|
| 3 | 11 | why complete, shrink partial, nine Rust integration files replayed |
| 2 | 13 | partial, including the example |
| 1 | 0 | none |
| 0 | 1 | Rust lib.rs module and reexport facade |
| Total | 25 | 6,415 Rust lines in scope |

The joined library verifies on native64 and wasm32 with 767 approved and
429 residual checks per target. The full suite passed 593 Rust vectors
in 39 batches plus six private tests on native optimized, ASan/UBSan,
Pilot and standalone Wasm. All 68 scenario checks and 19 playtest checks
passed with selected bodies replaced. All 59 integration cases and eight
unit tests returned from K. The last scenario check is a compile-fail
doctest. Two playtest cases directly executed the K drive. Both Wasm examples
completed 1,000 valid/refused pairs with unchanged 1,245,184-byte
memory, refused a 0xffffffff-byte input and recovered. Both original
JS seeds were detected under Node. All 32 mutation controls passed
and 73 individual K substitutions failed in their intended test groups. The repository check passed
all 22 regression cases, issue format, budgets and LLP validation.

The latest local integration merge brings in a4758abd. Compiler pin
dc92ac9bdf9c69cb80b57c2959c232341494323a. Exact3 pin
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. See BLOCKERS.md for minimal
reproducers. The Rust runtime still owns typed games, Sim, renderer and
replay effects, object storage, host IO, views and Wasm pointer loans.


## Timing and limits

Ten alternating history-600k pairs produced equal checksums. The final
ranges were 0.53–0.68 ms for Rust and 7.04–8.04 ms for K, including the
K ABI and UTF-8 validation. Maximum resident size was 2,129,920 bytes
for the combined process. This single workload regressed in K. No
whole-scenario performance claim follows.

The dependency snapshots do not yet implement an end-to-end K Sim,
renderer or recorder playback. K lacks the callable Rust game and
predicate interface, generic typed storage and portable fallible
allocation with stable Wasm loans needed here. The Rust adapter also
retains input event serialization, drive decoding, save/load and transfer
effects, owned report data, generic cause interning, scoped workers,
platform IO and contextual errors. Only why.rs is marked complete.

The installed Bun is 1.4.2 against 1.4.5. Node ran the upstream check
and seed bodies with an offline build hook. The Wasm object came from
freestanding compilation of the generated C. Compiler workarounds and
earlier failing outputs are recorded in research.md and the lane's
BLOCKERS.md. The only git diff --check warnings are inherited blank
lines in vendor/core/delivery/reader.lsrk and vendor/core/pose/math.lsrk.
All 82 dependency files were verified byte for byte.

The next integration step needs the real engine operations and portable
object ownership above. Replace the corresponding host effects, rerun
the complete checks and reassess each partial source row before granting
whole-crate rung 3. No push or compiler edit was made.
