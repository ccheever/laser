## For the lead

No schema changes requested. Physical line counts total 2780.

## Calling from inline

Join the files in sources.txt after walk. The typed functions accept
document IDs with a CsSu cursor and disjoint editable slices. The
alternative cs_su_run entry in entry.lsrk accepts a 24-word control
array and the same loans. It initializes cursors for one operation.
cs_su_shown returns a byte length and borrows only the original name.

Use a private copy of checked, acyclic tree rows. The caller supplies
valid UTF-8 and IDs, unique mutable subtrees and immutable replacement
values disjoint from those subtrees. Handles index rows r (four u32
words), cells c (u64), ranges g (two u32 endpoints), kinds h (0 for
text and 1 for edge lists), edges e and bytes b. Stack w is scratch
in u32 words. The caller can give a larger loan after a refusal.
Staged clones can point forward and share immutable spans. Walk them
by ID and copy reachable rows in publication order before sending
a serialized tree through cs_tree_load. Omit temporary rows.

Initialize unused control words to CS_NONE. Set words 0 through 4 to
the used row, cell, range, edge and byte counts. Word 5 selects the
operation and word 6 holds its root. For substitutions word 7 is a
list of pairs, each with a text key and expression (184) or text (197)
value. Set 8 to 0 for values or 1 to include calls. Words 9 through 13
hold the record name set, list of resource maps in attachment order, value-only set, callee map
and statement target map. Sets are lists of text handles. All maps
are unique by key. K uses the last nonempty resource map. Keep a missing callee map distinct from an empty one.

| Operation | Root and additional arguments | Result |
|---|---|---|
| 0 | Expression and value map | Substituted expression |
| 1 | Expression and environment | Substituted expression |
| 2 | Statements and environment | Rewritten body |
| 3 | Resource with args and pages | Rewritten request |
| 4 | Outcome subject | Rewritten subject and gate |
| 5 | Expression | Free names |
| 6 | Expression and reply list in 7 | Shared expression, consumed count in 21 |
| 7 | Expression, names in 7 and owner in 8 | Shared prop expression |
| 8 | Component | Resolved values, corresponding binding indices in 22 |
| 9 | Statements | Statement count |
| 10 | Actions | Hygienic actions |
| 11 | File | Ordered ambiguous rows |
| 12 | Ambiguous row | Message text |
| 13 | File and collection writes in 7 | Local expansion |
| 14 | Actions and collection writes in 7 | Lifted expansion |

A successful call returns 1 and updates the counts. Read result 16
and status 17. A request for another predicate answer has status 40
and a name in 19. Append the answer (0 or 1) to the previous replies
and start again on the original input. Derive failures 51 through 54
mean duplicate, cycle, depth and size, with span in 18 and text in 19.
For actions, write entries contain the span as their first field (186).
Read changed in 21, ordered errors in 22 and retained curried argument
names in 23. Reuse the original File for an unchanged local pass.

A zero return means discard every edit, including control outputs.
Retry from the original with more space for valid requests. A trap
also discards unpublished edits and leaves charge unknown. The test
adapter illustrates the retry loop in oracle/adapter/wire.rs. No pointer
or borrowed view survives a call.
