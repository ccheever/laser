# Compiled and inline components

Source the lane environment and run `./check.sh`. The
[observer](../corpus_cases/README.md) runs each original Rust test
in its own process. Four child state lifetime checks and one
composition check fail at the stock pin. An independent probe
submits the three state annotations beyond the first refusal.

| Original file | Cases | Source calls | Stock failures |
|---|---:|---:|---:|
| compiled_components.rs | 9 | 358 | 0 |
| compiled_components/generated_styles.rs | 1 | 309 | 0 |
| compiled_components/reviewed.rs | 22 | 55 | 0 |
| it/child_derive_costs.rs | 2 | 4 | 0 |
| it/child_state_lifetime.rs | 9 | 10 | 4 |
| it/compose.rs | 35 | 167 | 1 |
| it/unused_components.rs | 3 | 4 | 0 |
| Total | 81 | 907 | 5 |

The observer captures each outcome before the original Rust test
compares compiled and inline behavior. Of 854 outcomes, 806 are
encoded plans and 48 are refusal IDs. The replay includes those
plans, other compiled plans and the inputs and outputs of baking.
Each K target scans 910 source calls. The larger plans require
32,768 scratch words and a 1 MiB Wasm stack. The original source
and answer digests and the ordered outcome digest are independent
checks. The negative runs mutate lexing and plan encoding.

Rust executes the compiler, component comparison and child state
transitions. K replays the source bytes, encoded plans and refusal
records. The coverage ledger describes test inputs only.
