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
lead suite fails. [Combined results](combined.json) give the group exit
codes, build order and source hash. The [lead results](evidence.json)
and [comparison results](compare/evidence.json) give individual counts.
The shared record probe passed all 42 layouts in both directions on
all four targets, including all 194 integer fields. No name or layout
changed. The lead and comparison library has 1,336 verified sites and
1,082 residual checks, identical across targets.

- Lead passed 131 replays per arm, four ABI guards and five million
  generated comparisons. It rejected 46 selected faults and 15 early
  adapter returns.
- Compare passed 465 replays per arm, including 62 shrink, 84 verdict,
  78 property companion, 98 gate, 34 batch, 74 corpus and 35 record
  cases. It rejected 122 selected faults and 45 early returns.
  Seven differential checks each cover a million generated inputs.
  Integrated fixture checks cover 16 property programs, 32 paired
  observations and 108 comparisons on 54 scripts.
- See [the lead study](research.md) and [the comparison study](compare/research.md)
  for supplementary mutation samples, timeouts, survivors and retests.
- Both the unmodified recorded gate and a fresh Lean derivation agreed
  on 17 programs and 24 cases. The new JSON writer reproduced all
  60,909 bytes of the recording. The four default gate unit tests and
  the opt-in refusal of an edited record passed. The live Lean state-path
  comparison and all 14 tests of the real development dependent,
  exact-core-difftest, also passed.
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
and runner providers, project-relative path conversion, JSON reading,
diagnostics and typed case storage. The gate accumulates all digest frames
in a single u32-sized loan. Calls to missing providers still run in Rust
during integration. There is no independent-review or rung 3 claim.

## Group integration

The last fetch at 49a000de2 had two local groups and no incoming
group directory or type request. All eight open groups can now start
against the frozen interface. The next integration step is to build
their implementations and replace the corresponding Rust providers
as they land. No paths moved between groups. [LEAD-NOTES.md](LEAD-NOTES.md)
tracks the available interfaces and the baseline failure.
