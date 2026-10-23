# Diary — rust arm, rung 2

Append entries as you work, each starting with a UTC timestamp from `date -u +%H:%M:%S`
and one of these kinds:

- **friction** `[prior-clash|lookup|language|tooling]`: what you tried, what happened, what you expected, what you did instead,
  and roughly how long it cost. Every diagnostic you hit is a friction entry; quote it.
- **lookup**: something you had to find out, where you looked, whether you found it.
- **surprise**: behavior that differed from what the code appeared to say, for good or ill.
- **pleasure**: something that was easier than you expected.
- **checkpoint**: `green` (all tests pass and the benchmark prints) or `done` (after the
  idiomatic/fast pass), with the exact commands that proved it.

Specificity is the only thing that matters here. The people who build this language
read every entry. Do not propose language changes; describe what happened.

---

13:47:51 lookup: Read SPEC.md, DIARY.md, fixtures/goldens.rs, and the number/template JSON goldens. Found the required public API, byte columns, and JSON field order. The diary also requires a printing benchmark, so I will add a dependency-free example benchmark. About two minutes reading and planning.

13:50:04 friction [language]: The first cargo test found "error[E0382]: use of partially moved value: `token.kind`" at src/main.rs:36:37: binding the String in a combined enum arm moved part of the enum before I inspected its variant. I expected to be able to inspect the discriminant afterward. Changed both matches to borrow the enum and passed the borrowed string directly. Cargo also reported "error: could not compile `exact_lexer` (bin \"exact_lexer\") due to 1 previous error", "warning: build failed, waiting for other jobs to finish...", and the same error for the bin test target. About one minute.

13:51:08 pleasure: After borrowing the enum in the CLI, all 23 unchanged generated golden tests passed. A Python subprocess comparison also confirmed all 23 CLI outputs match the JSONL files byte for byte, including the large float and escape messages; the copied tests are byte-identical to fixtures/goldens.rs. No lexer corrections were needed after the first test run. Verification took about 25 seconds including compilation.

13:51:08 checkpoint: green. Exact commands: `cargo test --manifest-path exact_lexer/Cargo.toml --offline` (23 golden tests passed), and `cargo run --manifest-path exact_lexer/Cargo.toml --offline --release --example benchmark` (1700100 tokens in 431.589083ms; 11.71 MiB/s). Starting one bounded clarity/speed pass: reuse the indentation snapshot allocation, replace the temporary popped-level vector with a count and flag, and rustfmt only handwritten Rust files.

13:51:42 checkpoint: done. Completed the single bounded clarity/speed pass: reused indentation snapshot storage, eliminated a temporary vector on dedents, and formatted handwritten sources. Exact verification commands:

- `cargo test --manifest-path exact_lexer/Cargo.toml --offline` — all 23 golden tests pass.
- `cargo run --manifest-path exact_lexer/Cargo.toml --offline --release --example benchmark` — 1700100 tokens in 227.234792ms; 22.24 MiB/s (previous run 11.71 MiB/s; these are single local measurements).
- `for source in fixtures/public/*.exact; do exact_lexer/target/debug/exact_lexer "$source" | cmp - "${source%.exact}.jsonl" || exit 1; done` — all 23 CLI outputs still match byte for byte.
- `cmp fixtures/goldens.rs exact_lexer/tests/goldens.rs` — copied generated tests unchanged.
- `rustfmt --edition 2021 --check exact_lexer/src/lib.rs exact_lexer/src/main.rs exact_lexer/examples/benchmark.rs` — passes.

No dependencies added; SPEC.md and fixture goldens untouched. Stopping here.
