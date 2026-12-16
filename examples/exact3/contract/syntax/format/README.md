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
