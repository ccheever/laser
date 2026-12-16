# iOS admission

This group owns apple/tool/src/admit.rs. The table fixes the interface for the port. See coverage.csv for the implemented subset.

| Rust item | K counterpart | Owner and lifetime |
| --- | --- | --- |
| IosAdmissionRefusal with key, message, guidance, nodes and binding | AtIosAdmissionRefusal in ../types.lsrk | The job retains ordered refusal rows, text spans, ordered node lists and optional operand indices until the caller takes the result. Absent handles are 0xffffffff. |
| IosAdmissionRefusal::sites | at_ios_admission_refusal_sites | K builds a sorted unique set of node and optional binding pairs. The caller adopts the returned prefix. |
| format_refusal_guidance | at_format_refusal_guidance | K owns the ordered key and hint table and first match. The caller lends UTF-8 and owns the result bytes. |
| admit_ios_plan | at_admit_ios_plan | K starts the full check with links enabled. The caller owns the plan and app directory. |
| check_ios_plan | at_check_ios_plan | K orders provider requests, builds and groups diagnostics and decides when to stop. The caller retains provider data through completion. |
| ios_links (crate) | at_ios_links | K supplies the four link flags. Core link owns emission and lends a failure message. |
| product_refusals (crate) | at_product_refusals | K owns the product-specific ordered message list. |
| bar_menu_nodes (crate) | at_bar_menu_nodes | K owns candidate and accepted node sets for the lifetime of a plan check. |

Admission borrows validated plan tables. A manifest failure ends the check before haptics. The haptics job retains patterns. Only its success or error text crosses back. Selection supplies catalogue rows and link predicates. The adapter owns Rust ABI conversion and releases its borrowed buffers after taking the result.

Run `./check.sh` with the lane environment or set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, EXACT3_PIN and RUST_TREE. The oracle and adapter are scaffolding, excluded from port coverage.
