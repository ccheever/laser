# Local server study

The first decision tested is HTTP Host matching. The corpus starts with
the accepted and rejected lists from callback_tests.rs, then adds port
extremes, empty and malformed suffixes and 24 deterministic pairs.
A port equality inversion changes 43 of the 83 answers. The pinned base
005 ascii and radix files supply case folding. The standalone Rust timing
driver compiles the unchanged host_is_loopback body with rustc -O and
compares the generated native binding on identical inputs. Each pair
alternates order. Peak RSS from wait4 includes process launch. Neither
arm allocates in this loop. This measures no listener I/O.
