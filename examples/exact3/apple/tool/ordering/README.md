# Apple tool ordering

The table defines the interface for build/order_file.rs. See coverage.csv for implementation status. The three separate Rust test files export no public items.

| Rust | K and state ownership |
| --- | --- |
| MAX_ORDER_FILE_BYTES, ORDER_FILE_ENV | at_ordering_limit and at_ordering_env in read-only storage |
| ValidatedOrderFile, parse_bytes | at_validated_order_file_parse_bytes validates a transferred byte window and publishes ordered start and length pairs into the job's symbol store. AtValidatedOrderFile identifies those two frozen stores. |
| bytes, symbols | Immutable loans of the published windows. The job releases both after the last use. |
| load | at_ordering_load checks metadata and read completions before parsing. |
| stage_private | at_ordering_stage owns exclusive creation, collision retries, write progress and cleanup. |
| StagedOrderFile, path | AtStagedOrderFile identifies a distinct candidate and retained symbols. Borrow the candidate until release. |
| linker_args | at_ordering_linker_args writes the four ordered arguments. |
| verify_link_map, verify_link_map_order | at_ordering_map_read and at_verify_link_map_order consume the map, retain first live addresses and report the first failure. Temporary state ends on return. |
| Drop | at_ordering_release requests unlink once. |
| stage_optional, stage_if_configured | at_stage_optional and at_ordering_configured select staging from a path or environment completion. |
| append_link_tail | at_append_link_tail publishes the map prefix before optional staging and the executable suffix after success. |

The host lends storage, transports requests to the OS and converts published values for Rust callers. Run ./check.sh with RUST_TREE pointing at the pinned workspace and the compiler and build directories from the lane environment. The benchmark workload is repeated validation of the launch fixture, timing paired batches including result disposal with peak RSS per process. This is a baseline only.
