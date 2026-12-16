# Runtime and test support

Run `./check.sh` after sourcing the lane environment. The
[observer](../corpus_cases/README.md) runs each original test and
records inputs at the runner and kernel boundaries in temporary
copies of support/core_runner.rs and support/test_kernel.rs.
Neither support file declares a separate test. The tests below
exercise those helpers.

| Original file | Cases | Source calls | Stock failures |
|---|---:|---:|---:|
| behavior.rs | 1 | 1 | 0 |
| behavior/conditional_attribute_selection.rs | 8 | 46 | 0 |
| behavior/duo_lab.rs | 2 | 33 | 0 |
| it/calls.rs | 41 | 99 | 0 |
| it/calls/values.rs | 10 | 27 | 0 |
| it/fns.rs | 8 | 21 | 0 |
| it/function_graph.rs | 2 | 7 | 0 |
| Total | 72 | 234 | 0 |

Both targets scan all 234 source calls. The plan checks include
79 starts of the engine. A separate set of 93 checks includes

* 42 support traces with 90 action or URL messages, 202 test ID
  lookups, 202 node requests and 63 event targets
* 28 conditional selection tables, validating the plan and table
  hashes and the version two JSON
* 23 actual device driver documents, checked against the Rust
  digest and parsed as JSON.

The trace checks validate recorded operations and payloads.
Rust still runs the compiler, engine, actions and original assertions.
The negative runs change tokenization, plan encoding, support
record validation and digest comparison.
