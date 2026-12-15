# Session web study

## Measurement rule

The workload is receipt-key validation and construction of an owned
Result over two valid keys, one malformed key and null. Alternate Rust
and K first over eleven pairs of 100,000 calls. Report raw elapsed
nanoseconds and the output payload bytes allocated in each arm. Both
arms use the same Rust Value input, own one String per answer and drop
it immediately. K has a 96-byte staging array in the FFI caller. The
timer includes conversion across that boundary. Compare individual
answers before timing. No claim about full browser performance follows.
Reference build had -Cpanic=abort. A rustc harness using unwind failed with
"the crate exact_session_host requires panic strategy abort which is incompatible
with this crate's strategy of unwind". Compile the harness with the same
panic setting. Tests use Cargo's unwind profile.

The first differential compared 53 Rust results and one million generated
inputs. A length mutation failed the replay. The first timing medians were
3,536,125 ns for Rust and 3,042,792 ns for K. Capacities were 64, 64, 69
and 69 bytes in each arm. These are output capacities, not peak RSS.
No speed conclusion follows from one section on a shared machine.
