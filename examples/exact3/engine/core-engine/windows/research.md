# Windows experiments

[observed] The first check compiles the unmodified WindowWaker section from
app.rs with rustc -O to access its atomic in both benchmark arms. The test
records wake counts and closed state through two closes. One inverted
dispatch mutation fails. See evidence.json and oracle/bench.txt. Both
timed loops reuse two Arc instances, with no per-probe allocation. K passes
one u8 and returns a bool through the native ABI. The samples on this
shared machine are noisy. No parity or integrated performance claim.
The registry, retention and teardown are outside this first probe.
