# Change request T4: performance

You are maintaining the expression parser in this package. Its output is correct (the dump of every input matches the reference byte for byte) but it is too slow and uses too much memory on large inputs. Make it fast without changing a byte of output.

**Budget**, on this machine, for `bench/input.exact` (900 KB, about 6,000 items; `bench/golden.json` is the exact expected output): CPU time (user+sys) at most 120 ms and peak resident memory at most 50 MB, measured with `/usr/bin/time -l` on a release/native build, median of five runs. Get as close as you can in this session; if you cannot reach the budget, stop when further work would change output or when you have exhausted the approaches you can see, and say what blocked you.

**Constraints.** Every existing test keeps passing. The dump of `bench/input.exact` must stay byte-identical to `bench/golden.json` after every change; check it each time. Do not change the lexer's or parser's accepted language or error messages. You may change data representation, output construction, allocation strategy, and the order of work.

**Diary.** Keep DIARY.md as you go: one line per step you took and one per friction, each friction tagged with exactly one of `prior-clash` (you expected another language's behavior), `lookup` (you had to find out how to do something), `language` (the language or its libraries lacked or obstructed what you needed), `tooling` (the compiler, test runner, or diagnostics got in the way), with the construct named. At the end add a line `resident bytes per node:` with peak resident memory divided by the number of AST nodes in the benchmark (count them however the program can), and a line `final: cpu_ms=<median> rss_mb=<median> output=identical|differs`.

**Toolchain.** This is a Cargo package; run the tests with `cargo test --release`, build with `cargo build --release`, and run the dump as `target/release/exact_lexer bench/input.exact > out.json`; measure with `/usr/bin/time -l target/release/exact_lexer bench/input.exact > /dev/null`.
