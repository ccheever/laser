# Registered products

Run `./products/check.sh` from the crate directory. It captures the twelve
ordinary product, grid and flex tests and the example inputs in a fresh
copy of the pinned workspace. It also runs the six original examples
without capture hooks in release mode, then drives those same host
services with the K plans. The ordinary block and parity suites keep
their original assertions.

| Rust entry | K entry |
|---|---|
| block_only, block_and_flex, full_layout | lb_product_registry and lb_product_node, ids 0–2 |
| with_columns and px | lb_product_registry, lb_product_node and lb_product_poll, id 3 |
| block_without_inline and text_only | lb_product_registry and lb_product_node, ids 4 and 5 |
| common::run | lb_product_node, lb_product_poll and lb_product_pixels |

The caller lends 24 little-endian words to `lb_product_call` and supplies
16 output words. Request 36 takes the product id and returns the factory,
registration bits, session, generation, definite inline size and poll
budget. Request 37 takes a node index. The reply carries the parent slot,
display, definite dimensions, columns and packed text. A zero first word
ends the insertion sequence. Request 38 takes a poll tag, root dimensions
and the second child's horizontal offset if present. K chooses another
step, shaping, publication or a failure and emits the UTF-8 output.
The typed bridge owns the opaque host keys, job and shaping tickets.
The other layout solvers remain external registrations.

The ignored `release_link_map_proves_paid_by_use` test requires GNU LLD.
Apple ld rejects its map option. On Darwin the driver verifies that
specific failure and then reads live symbol ranges from Apple link maps
and demangled names from llvm-nm. Both builds must link flex, grid,
columns, text and lookahead in exactly the requested combinations. The
evidence records the GNU test separately. The all-products adapter binary
is only for the runtime protocol and output comparison. Link checks use
the six independently linked original entry points.
