# Contract syntax formatting

The formatter borrows the parser's checked File, token and concrete syntax
trees in the representation in [PLAN.md](../PLAN.md). Source and result
are UTF-8. A printer call owns its scratch cursors, width decisions and
the initialized prefix of the caller's disjoint destination. All indices
are u32 and all total byte charges use u64. Drop the unpublished generation
on failure, cancellation or trap. A trap has unknown charge. Retry from
the same immutable input with fresh loans. Keep the original document
alive through both comparisons. Only publish after the final acceptance.

| Rust entry or item | K interface | State and responsibility |
| --- | --- | --- |
| fmt::WIDTH | CS_FMT_WIDTH | K constant, 100 scalar columns |
| fmt::format | cs_format | Printer requests a checked normalized parse |
| fmt::format_checked, format_checked_in | cs_format_checked | K selects validation, CST layout, token comparison and semantic check. Caller owns its check closure and its error type |
| fmt::format_scoped | cs_format_scoped | K requests both caller validations and unnormalized parses in order |
| fmt::semantic_eq | cs_semantic_eq | K compares two borrowed roots with positional data erased |
| fmt::format_canonical, fmt_slate::format_slate, format_slate_in | cs_format_slate | K schedules raw parses, conversion, optional-type edits, layout and the final comparison |
| fmt_slate::rewrite_legacy | cs_fmt_tokens, cs_fmt_blocks | K owns both passes and optionally logs source boundaries for rejected conversions |
| origin::Boundaries, Default, mark | empty pair loan, cs_fmt_mark | K appends output and input byte offsets in order |
| origin::Boundaries::restore_errors | cs_fmt_restore | K projects byte ranges and rounds them to authored UTF-8 boundaries |
| origin::authored_errors | cs_fmt_authored_errors | K replays both maps in reverse pass order without changing error identity or order |

The parser, lexer, optional-type edit producer and normalization are separate
groups. A Rust adapter may answer parser requests and invoke caller closures.
It must leave spacing, rewriting, comparison, error projection and publication
to K. Check the [coverage table](coverage.csv) for delivered entries.

## Running the checks

Use the pinned environment with LASER, LASER_LEAN_CHECK, LASER_PIN,
LASER_CACHE_DIR, CARGO_TARGET_DIR, EXACT3_PIN, RUST_TREE and the pinned
Rust toolchain. Run from this directory.

- `./check.sh build` verifies the graph with Lean and builds the native
  static library and a Wasm export without reading Rust.
- `./check.sh` also harvests the original fixtures, checks the committed
  vectors, installs a disposable adapter, runs the unmodified syntax and
  validate suites, then runs the probes, generated comparisons, three K
  builds, Wasm replay and negative controls. The first printed path is
  the scratch directory. The last names its evidence.json.
- `./check.sh mutate` adds a sampled kmutate sweep with seed 41 and two
  sites per production file. It checks the focused Wasm replay against
  the same vectors. The sample is small. See oracle/mutations.tsv and
  mutation-survivors.tsv. No cached result substitutes for a fresh run.
- `./check.sh bench` prints nine alternating pairs of release timings for
  legacy rewrite plus the combined process memory high-water mark.

The additional contract-lower check runs in the same disposable workspace.
After a full check, set FMT_WORK to its printed directory, and run the
following from the format group with the same environment.

```bash
group=$PWD
(cd "$FMT_WORK" && export TMPDIR="$PWD" && bash "$group/oracle/adapter/lower.sh")
```

## Ownership boundary

The overlay replaces all three assigned bodies. It forwards typed loans
through the tree group's K store, using the normalize group's generated
Rust schema codec. The adapter owns Rust allocation of backing buffers,
ABI conversions, retry and closure dispatch. K chooses operations, advances
the cursors, computes each result and decides when a staged result may be
published. K consumes the shared K lexer and CST builder. The crate's Rust
parser and normalizer still supply the external File, event stream and
optional-type edits. This group certifies only its four inventory rows.
[NOTES.md](NOTES.md) describes loan sizes and the request protocol.

The nine implementation files total 1,680 lines of K. Scaffolding excluded
from the ledger includes 379 lines under oracle/adapter, 514 lines of
other oracle scripts and harnesses, 47 lines of check.sh and 130 lines of
private K tests. These counts exclude fixture data, results, the shared
codec generator and generated scratch files.
