# Shared style interfaces

These files are relative to the style directory. Copy each published
file unchanged beside its consumers. Import each record directly from
its defining file. Keep the layout of a published record fixed. The
older declarations in types.lsrk remain frozen.

## Comparison expressions

Import KsComparisonPool and KsComparisonView from shared/records.lsrk
and the following public operations from shared/comparison.lsrk.
[The cross-file tests](shared/comparison_tests.lsrk) show the imports
and exact argument labels.

| Entry | Contract |
|---|---|
| ks_comparison_new | Return an empty owner for a separate u64 backing array. |
| ks_comparison_insert | Pass the owner and its data with edit, a nonzero u64 identity and one immutable tree. Zero rejects invalid input or conflicting content. A result above capacity requests that many words and preserves the previous prefix. Otherwise the insertion or identical reuse succeeded. |
| ks_comparison_find | Borrow a block by full identity. A zero key in the view indicates absence. Read the half-open range starting at first with length words. |
| ks_comparison_remove | Remove the entry and compact the live prefix. False means missing. Reacquire every view after an edit. |
| ks_comparison_inputs | For a complete preorder tree return percentage and rem dependency flags in bits 0 and 1. |

The pool holds used and count as u32. A view holds a u64 key and
two u32 offsets, first and words. Give the operations initialized,
nonaliasing buffers and a prefix maintained by the pool operations.
The caller retains the whole buffer through its last read. No borrowed
pointer is stored. A grow operation copies the used prefix. Release
all storage together when the snapshot expires. A required size over
u32::MAX cannot be supplied in one slice.

Use the preorder pairs in [calc](calc/NOTES.md). This is a snapshot
of evaluated environment leaves for one Env, after substitution of
text entries. The object stores and selects those trees. It does not
parse CSS or mint a new global identity. A key cannot be reused with
different leaves in the same snapshot.
