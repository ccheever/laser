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

## Implemented boundary

The table above describes the intended final interface. Only the following
pieces are executable today.

- [Cells](cells.lsrk) takes key, count and value IDs. K writes the ordered
  first choice and one change per subsequent row.
- [Inert](inert.lsrk), [handlers](handler.lsrk) and [actions](actions.lsrk)
  own forwarding and scoping, sink classification, ordered comparisons,
  handler type discovery, deduplication, matching and action text.
  The Rust adapter reads the syntax graph into loans, selects components
  and reserves names in first occurrence order. It stores the signature
  table. Role spellings and event vocabulary come from the vendored
  providers joined in [capture.py](oracle/capture.py).
- [Gallery](gallery.lsrk) owns literal escaping, first lines, suffix
  selection and Git reply classification. [Placement](placement.lsrk)
  decides path scope, overwrite permission and relative rendering over
  interned OS components. Rust supplies canonical paths, repository and
  file metadata, lossy display bytes, identifiers and system calls.
- [Generation](generate.lsrk) starts after the probe. It requests whole
  or isolated compilation, attributes lines, selects the first error
  and terminates on success, lack of progress or exhaustion. Rust keeps
  the graph and refusal messages. It loads manifests and packages, places
  components, builds calls and placeholders, writes and compiles sources.
- [Previews](previews.lsrk) selects by name and validates options.
  [Inspection](inspection.lsrk) computes visible labels and frame facts.
  Rust still owns listing and verification entry points, synthesized
  syntax, compilation, boot, layout and JSON. The driver group owns the
  build and bake operations used by the visual tests.

## Reproduction

Run from the group directory. The scripts stage sources in scratch,
build with Lean, check each committed transcript against Rust, run K
tests in three modes and Wasm, and compare mutation survivors with the
[ledger](mutation-survivors.tsv). The ordinary command also runs both
Cargo suites. Check `failed_steps` and `integrated_clean` in the output.
An identical failing baseline still precludes rung 3.

```sh
./check.sh
./check.sh --group
./check.sh bench
```

The oracle has 1,649 lines of Python, Rust and include files outside
the adapter, plus 630 in the adapter directory. Counts exclude vectors,
fixtures, the shell launcher, shared harness files and generated bindings.
All are scaffolding. The adapter modifies a separate scratch tree only.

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

For the other sections use a quoted UTF-8 value with control bytes, a
four-record Git reply, the shipped relative design path case and a
scripted unplaced refusal followed by one successful and one failing
isolated cell. Return an owned string, a Boolean, an owned path and an
ordered request log plus refusal bitmap respectively. Compare 11 pairs
as above, using Rust repeats to detect host noise. The retry comparison
excludes the external compiler. Record these as section baselines only.

The visual observation target runs the original nine tests with a
recording module for Rust compile calls. Accepted rows record acceptance.
Rejected rows retain the ID, line and diagnostic text. The original
assertions still check baked styles and capabilities. These inputs await
the driver and are excluded from K test counts.
