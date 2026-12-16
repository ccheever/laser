# Gallery and preview group

This is the interface plan for the five gallery rows of [PLAN](../PLAN.md).
See [coverage](coverage.csv) for implemented portions. The driver directory
currently has only its ledger. Its graph, compiler and bake results must be
borrowed for the duration of a call.

| Rust item | K counterpart | Ownership |
|---|---|---|
| gallery::cells | cli_cells | K selects ordered property and value indices in caller loans. The caller owns immutable interned strings and releases results after copying. |
| gallery::Cell | CliCell (47) | Preview owns component, identity, pairs, optional variation and first refusal in the result store. |
| gallery::Gallery | CliGallery (48) | Preview publishes source path and cells together. Caller releases the store. |
| gallery::generate | cli_generate | Preview owns staging, placement, argument generation, source and retries. Host performs filesystem and git operations. Driver owns load and compile completions. |
| inert::Signature | ordered pairs of name and type IDs | Inert owns deduplication and order. |
| inert::Inert, new, action, declarations | CliInert (49), cli_inert_new, cli_inert_action, cli_inert_declarations | One signature table per generation. Names are reserved in the gallery namespace. |
| inert::Sink::{Image,PathData} | CliSink (50), tags 0 and 1 | Copy only. |
| inert::names_symbol, shows_image, draws_path, style_sample | cli_inert_sinks | K owns scope and forwarding traversal over a borrowed component graph. |
| inert::role | cli_inert_role | Read-only symbol roles from kernel style. |
| inert::compared_literals | cli_inert_compared | K selects unique literal IDs in first encounter order. |
| previews::previews_path_json | cli_previews_path_json | Preview owns filtering and listing over a borrowed loaded file. |
| previews::verify_previews_path_json | cli_verify_previews_path_json | Preview owns options, synthesized roots, validation and ordered results. Driver owns compilation, runner and layout. |

All IDs are u32. Strings from Rust str are already valid UTF-8. Views
expire on return. An error never publishes scratch as a successful result.
Keep Rust shipping pending full differential, ownership and integrated gates.

## Measurement plan

Measure cells on a repeated multi-property input, including duplicate keys
and empty options, with the same eager owned output. Alternate optimized
Rust and K pairs, record a Rust repeat as noise control and compare
allocation costs. Require the paired interval to favor K and the integrated
path to agree before considering adoption. Record any unresolved gap.

Run `./check.sh` with the lane environment, or set RUST_TREE and the
tool and output variables from PORTING. Run `./check.sh bench` for
allocation requests and paired times in nanoseconds. The Rust oracle,
driver and adapters are scaffolding and excluded from K coverage.
