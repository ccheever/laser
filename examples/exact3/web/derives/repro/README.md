# Missing owner tables

The first three probes show what is missing if a caller has only the
published records. Stage the same types as the group check. From the
derives directory with the lane environment set, run

```sh
mkdir -p "$CARGO_TARGET_DIR/derives/probes"
cp ../types.lsrk repro/*.lsrk "$CARGO_TARGET_DIR/derives/probes/"
for name in derive_scope leaf_slots visit_scope word_loan
do
    "$LASER" check "$CARGO_TARGET_DIR/derives/probes/$name.lsrk"
done
```

At 91ed8193, 335a4d45 and 3214567e, derive_scope at 6:2, leaf_slots at 7:2 and visit_scope at
7:2 each give LSR0107, unknown method `at` for this receiver. Each
field is a u32 handle. Indexing it directly is invalid. The parent must
lend a generation's records, or run the corresponding resolver and return
its facts and first diagnostic. See [the proposed contract](../NOTES.md).

The combined link now uses active/walk.lsrk for active access, depends
and writable walks. It uses facts/payloads.lsrk for address seeds and
requests. These functions take projected rows. They cannot dereference
a generation's plan and scope handles, resolve a lexical capture or
execute the expression owner's finite callback. The linked adapter
still reads the plan to supply those inputs.

The line shares below estimate the scope of the dependency. Count
inclusive regions of the pinned Rust that acquire or use the missing
facts, including mixed routines. These numbers include K decisions and
exclude downstream consumers. They do not measure remaining Rust LOC or
earn coverage.

| Source | Capability | Regions | Affected |
|---|---|---|---:|
| derive.rs | Resolve a body in a lexical scope with its page, active reads, lowering outcome and cache owner | 9–11, 39–85, 112–204, 273–341, 405–441, 496–535, 537–690 | 443/767 (57.8%) |
| leaf_updates.rs | Borrow a generation's active leaf facts including writable mask, node uses, transitive reads and slot order | 5–149, 211–224 | 159/338 (47.0%) |
| visit_writes.rs | Walk binding sites to finite alternatives and address attachments, retaining site and sink identities | 15–21, 35–86, 103–138, 163–187, 240–410 | 291/733 (39.7%) |

The separate word_loan probe reaches LSR0107 at 5:2, unknown Arena
method `as_slice`. The selected-slot union uses Arena[u8] with indexed
access. It needs no word-slice loan.
