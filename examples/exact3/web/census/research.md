# Web accounting experiment

[Observed] The private Census type cannot be reached from an external
integration test. A sibling test in a scratch copy links the crate and
can read the original method and the real feed plan without widening
the public API. The crate sources and upstream tests in RUST_TREE stay
unchanged. The test module only adds a vector writer.

[Observed] The isolated one_handler workload in [baseline](baseline.json)
uses the original Rust method compiled with rustc -O and the generated
K binding over release code. One million calls per process include
construction of the owned Rust error string on both paths. The sample
includes the ABI and allocation, but excludes process startup from
elapsed time. Peak RSS covers the entire process. The K path was slower
on this shared machine. The small RSS differences do not establish an
allocation advantage. No shipping or parity inference follows.

[Observed] clang on this host initially reported "posix_spawn failed:
No such file or directory" during wasm32 linking. check.sh exposes the
pinned rust-lld under the name clang expects in scratch space.

[Observed] The second slice compared Rust settlement messages, publication
masks and per-binding build marks on the feed fixture and hand-built streams.
The sorted arena merges duplicate keys. Distinct class sets collapse to
single, mixed markup/script, or conflicting, plus an independent build bit.
This suffices for checking, but cannot reproduce an arbitrary class list for
the publication JSON. Rust retains that map. There is no state sharing
between attempts in the K implementation. Inserting a key in reverse order
moves a suffix, so a reverse-ordered publication can take quadratic time.

[Observed] The initial adapter passed 29 filtered library tests with three
ignored, observing all seven K entry points. This is a development check.
The integrated rung still needs the crate and a real dependent. The first
mutation sweep found an unexercised propagation of negative output lengths.
A short write followed by another append must preserve the refusal.
