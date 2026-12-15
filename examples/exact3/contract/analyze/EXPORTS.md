# K exports for contract-analyze

| Rust item | K import | File to vendor | Consumer |
|---|---|---|---|
| Analysis and check_all | CaAnalysis, ca_analyze_wrapper, ca_wrapper_messages | [shared/analysis.lsrk](shared/analysis.lsrk) and sibling ca_engine.lsrk | contract/cli/src/assert_scenarios.rs (1,420 lines) |

The names, field order and status meanings below are fixed. Prepare
the two siblings in a build or vendor directory from this checkout.

```sh
python3 -B shared/vendor.py DEST
```

This copies analysis.lsrk unchanged and writes ca_engine.lsrk from
the committed K modules in analyzer dependency order. Ship both together.
No Rust tree or compiler is needed to prepare them. Put the importing
K file beside them, as in [the consumer test](oracle/consumer.lsrk).

```text
from "analysis.lsrk" import CaAnalysis, ca_analyze_wrapper, ca_wrapper_messages

let result=ca_analyze_wrapper(checked: x, edit work: w, edit diagnostics: d)
```

The caller supplies the **checked synthesized wrapper**. Synthesis and
type checking precede this call in the CLI. Use the preorder document
in [README.md](README.md#abi-and-storage). Each row contains the tag,
six u32 fields and its UTF-8 text, followed by its children. The
[tags](tags.lsrk), [shape tags](members.lsrk), [producer](oracle/adapter/wire.rs) and the three
operation-7 wrapper fixtures at zero-based indices 1600–1602 in [oracle/vectors](oracle/vectors) give
the exact row order. In particular use the authored components with
the synthetic host first, the expanded root, owner and retained rows,
then component type tables. Append a shape row (116) for each declared
shape with the shape name as text. Its field rows (117) carry each
field name and have one TYPE child with the declared type spelling.
Preserve declaration order. Span indices refer to the producer's table.
Lend zeroed u32 work words and a disjoint u8 output. Start with twice
the input length in words and at least 512 output bytes. The caller
owns all three buffers. Keep the checked document alive for lowering.

CaAnalysis is a public Copy record with two u32 fields in order,
`status` and `bytes`. The latter measures the published prefix of d.

| status | Meaning and action |
|---|---|
| 0 | Success. Rust Analysis has no fields. Carry this result alongside the same checked wrapper into lowering. |
| 1 | Ordered AnalyzeError records in d. Consume them or use the message helper below. |
| 2 | Inconsistent checked input that would panic in the reference. The prefix starts with 0xff followed by the panic text. Stop. |
| 0xffffffff | Discard both scratch buffers, grow them, zero the work loan and retry. |
| 0xfffffffe | Invalid document structure or UTF-8. Stop. |
| 0xfffffffd | Input or loan exceeds the wire limits in README.md. Stop. |

Only status 0 permits lowering. A trap publishes nothing. A primary
record is a zero-terminated ID, a little-endian u32 span index and a
zero-terminated message. A following empty ID attaches a related note
to the previous primary. Within text 0xfe represents U+0000. Read the
four binary bytes of a span together, even when they include zeros.

On status 1 call
`ca_wrapper_messages(result:, edit diagnostics: d)` once on that same
output. It consumes the records in place, restores embedded zeros and
returns the byte length of the primary messages joined with `"; "`.
The CLI adds the component-specific assert-eval prefix and its own
scenario span. Copy any needed records before compacting. A wrong
status, out-of-range length or truncated field returns 0xffffffff.
The output is then unusable. No reference escapes either operation.
