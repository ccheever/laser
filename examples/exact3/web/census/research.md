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
