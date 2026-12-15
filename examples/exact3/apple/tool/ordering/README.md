# Apple launch ordering

The ordering group owns apple/tool/src/build/order_file.rs. All Rust
tests stay in place. Run `./check.sh` with the port environment and
RUST_TREE set. Use `./check.sh bench` for the paired baseline.

| Rust surface | K counterpart | Owner |
| --- | --- | --- |
| MAX_ORDER_FILE_BYTES, ORDER_FILE_ENV | at_ordering_limit, at_ordering_env | K constants |
| ValidatedOrderFile, Clone, Debug, Eq, PartialEq | AtValidatedOrderFile, frozen bytes and ordered span list | Validation job transfers the immutable buffers on success. Rust projects the public Vec and String types and their derived traits. |
| parse_bytes | at_validated_order_file_parse_bytes | K checks bytes and selects spans. Only success publishes the list. |
| load | at_ordering_load | K requests metadata and read and checks both sizes. |
| symbols, bytes | AtValidatedOrderFile.symbols, .bytes | Read-only loans from the validated value |
| stage_private | at_ordering_stage | Stage job owns the candidate, retries and write cursor. The host supplies pid, atomic nonce and OS primitives. |
| StagedOrderFile, path | AtStagedOrderFile, .path | Stage retains path and ordered symbols through release. |
| linker_args | at_ordering_args | K emits arguments in order into an exclusive buffer. |
| verify_link_map | at_ordering_read_map | K requests map bytes before checking the staged symbols. |
| Drop | at_ordering_release | Stage requests one unlink on release. |
| stage_optional, stage_if_configured | at_stage_optional, at_ordering_configured | Build owns the optional stage. K decides whether to load and when to publish arguments. |
| append_link_tail | at_append_link_tail | Build retains the prefix if staging fails. |
| verify_link_map_order | at_verify_link_map_order | K owns the live address index and first failure. |

The host executes one requested primitive per completion and keeps OS
objects and Rust ABI values alive across calls. All algorithm scratch
dies with the call. No shipping change is proposed.

Primary workloads are order parsing, map verification and their combined
path through the public adapter. Compare alternating paired elapsed times
with the original optimized Rust and a repeated Rust noise control. Report
median K/Rust, a paired bootstrap interval and memory. Require an interval
wholly below one on each workload before proposing adoption.
