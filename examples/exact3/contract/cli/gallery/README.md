# Gallery and preview group

This is the interface plan for the five gallery rows of [PLAN](../PLAN.md).
See [coverage](coverage.csv) for implemented portions. The driver supplies compile-pass dispatch.
Rust keeps the syntax, analysis, plan and baked-session objects live.

| Rust item | K counterpart | Ownership |
|---|---|---|
| gallery::cells | cli_catalog, cli_cells | K interns text in an arena, expands variants and publishes first differences. The caller supplies raw spellings and output loans. |
| gallery::Cell | CliCell (47) | Preview owns component, identity, pairs, optional variation and first refusal in the result store. |
| gallery::Gallery | CliGallery (48) | Preview publishes source path and cells together. Caller releases the store. |
| gallery::generate | cli_generate | Preview owns staging, placement, argument generation, source and retries. Host performs filesystem and git operations. Driver owns load and compile completions. |
| inert::Signature | ordered pairs of name and type IDs | Inert owns deduplication and order. |
| inert::Inert, new, action, declarations | CliInert (49), cli_inert_collect, cli_inert_publish, cli_inert_action | One signature table per generation. Names are reserved in the gallery namespace. |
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

- [Catalog](catalog.lsrk) interns exact strings and OS path bytes.
  It returns the first changed column or the unchanged width.
  [Cells](cells.lsrk) takes key, count and value IDs. K writes the ordered
  first choice and one change per subsequent row.
- [Inert](inert.lsrk), [handlers](handler.lsrk) and [actions](actions.lsrk)
  own forwarding and scoping, sink classification, ordered comparisons,
  handler type discovery, deduplication, matching and action text.
  [Bindings](bindings.lsrk) collects each selected handler from a
  common tree, reserves names in encounter order, and formats declarations
  in signature order. Rust projects syntax and retains the resulting
  buffers across calls. Role spellings and event vocabulary come from the vendored
  providers joined in [capture.py](oracle/capture.py).
- [Gallery](gallery.lsrk) owns literal escaping, first lines, suffix
  selection and Git reply classification. [Placement](placement.lsrk)
  decides path scope, overwrite permission and relative rendering over
  interned OS components. Rust supplies canonical paths, repository and
  file metadata, raw component bytes, lossy display text and system calls.
- [Generation](generate.lsrk) starts after the probe. It requests whole
  or isolated compilation, attributes lines, selects the first error
  and terminates on success, lack of progress or exhaustion. Rust keeps
  the graph and refusal messages. It loads manifests and packages, places
  components, builds calls and placeholders, writes and compiles sources.
- [Previews](previews.lsrk) selects by name and validates options.
  [Options](options.lsrk) folds attributes, retaining successful values
  across invalid repeats and emitting ordered diagnostics.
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

The oracle has 2,323 lines of Python, Rust and include files outside
its adapter and 686 lines in the adapter directory. The counts exclude
vectors, generated bindings, fixtures, shared runners and the shell
launcher. All these files are scaffolding. Only the
scratch copy receives the adapter. The independent entry roster covers
all live calls. For each one a negative binary first skips the call.
The next control requires the observable answer to change when a
successful K response is marked. Substituting the stock result after
the same call must lose that sensitivity and fail the check. The
[mutation receipts](oracle/samples) retain raw tables, the tested
commands, input hashes and pin. Update a receipt only after checking
the surviving lines against the ledger.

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
recording module for the adapted compile calls. Accepted rows record acceptance.
Rejected rows retain the ID, line and diagnostic text. The original
assertions still check baked styles and capabilities. The focused suite traces
the K driver separately for every case. The host still executes bake.
