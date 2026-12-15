# Contract difftest integration

[GROUPS.tsv](GROUPS.tsv) fixes ownership of 41 Rust files.
The lead closed the initial group and holds compare. Its five files
have differential coverage. Rust still owns parts of lib.rs, gate.rs
and property_corpus.rs. See [the complete path list](aggregate.csv)
and [comparison study](compare/research.md). Keep shipping Rust.

| Highest evidence | Rust files | Physical Rust lines |
|---|---:|---:|
| 0, other groups | 31 | 13,657 |
| 1 | 0 | 0 |
| 2, complete sources | 5 | 820 |
| 2, partial sources | 3 | 1,527 |
| 2, replayed test files | 2 | 109 |
| 3 or 4 | 0 | 0 |

## Verification

Run `./check.sh` from the crate with the port environment sourced.
The combined check builds native and Wasm libraries in dependency
order and runs each landed group's independent tests even when the
lead suite fails. Individual evidence lives beside each writer's ledger.
The shared record probe passed all 42 layouts in both directions on
all four targets, including all 194 integer fields. No name or layout
changed. The lead and comparison library has 822 verified sites and
683 residual checks, identical across targets.

- Lead passed 131 replays per arm, four ABI guards and five million
  generated comparisons. It rejected 46 selected faults and 15 early
  adapter returns.
- Compare passed 322 replays per arm, including 62 shrink, 84 verdict,
  78 property companion and 98 gate cases. It rejected 59 selected
  faults and 27 early returns. The Rust and K comparison includes
  one million jobs at each of the four boundaries. Checks also cover
  the 16 real property programs, with 32 paired observations.
- See [the lead study](research.md) and [the comparison study](compare/research.md)
  for supplementary mutation samples, timeouts, survivors and retests.
- The unmodified recorded gate matched 17 programs and 24 cases.
  Four default gate unit tests and the opt-in fresh derivation refusal
  passed. The live Lean state-path comparison and all 14 tests of the
  real development dependent, exact-core-difftest, also passed.
- The benchmark alternated nine measured pairs after warmup. One
  million bounded draws took 2.22 ms median in Rust and 7.28 ms in K.
  Both reached 1,536 KiB peak RSS. The sample includes one FFI call
  per K draw.

## Integration blocker

Both stock and adapted default crate runs passed 101 tests, failed
one and ignored ten. The check exits 1. Both report the same error at
suggest_tests.rs:211.

    not suggested without existing block: caltrain: chooseScheme writes only none

An additional run of all ten opt-in tests passed five and failed five
on both implementations. Four lowering checks report 61 plan opcodes
against 54 in Lean. One timer test got two receipts and expected zero.
See [the supplementary results](oracle/ignored.json). The fixture
helper copies the two local file packages into scratch. No shipping
code, gate input or expected output was changed.

The remaining comparison work needs the compiler, script, property
and runner providers, filesystem traversal, JSON processing and
batch orchestration. The gate currently accumulates all digest frames
in a single u32-sized loan. Calls to missing providers still run in Rust
during integration. There is no independent-review or rung 3 claim.
