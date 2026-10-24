# Rung 5: an ordered record store on a B-tree, with cursors

You are writing a command-line program that keeps records in memory in a
B-tree and answers a script of operations. The structure is part of the
specification: the `stats` operation reports the tree's height and node
count, which are determined exactly by the algorithm below, so a sorted
list or a hash map will not match the goldens. `fixtures/public/*.ops` and
their `*.out` goldens were produced by a reference implementation of this
document; your output must match every golden byte for byte. Where prose and
a golden disagree, the golden wins, and the disagreement is worth a diary
entry.

## Invocation

The program reads the script file whose path is the first command-line
argument, or, when there is no argument, the path in the environment
variable `KV_INPUT` (some toolchains pass environment more easily than
arguments; accept both), and writes one output line per operation that produces output, each
ending in `\n`, to standard output. It exits 0.

## Records

A record has a key, an unsigned 64-bit integer, and a value with three
fields: `name`, a string of ASCII letters, digits and underscores (1 to 64
characters); `qty`, a signed 64-bit integer; and `tags`, a list of 0 to 16
strings, each following the same rules as `name` (alphabet and 1 to 64 characters). A record prints as one line:
`KEY NAME QTY TAGS`, where `TAGS` is the tags joined with `,` or `-` when
there are none. Decimal integers print without leading zeros or `+`.

## Operations

The script is lines of ASCII text, each ended by a line feed (`\n`); a
carriage return is an ordinary character, not part of a line ending, and the
last line may omit its line feed. An empty line (no characters at all) or one
starting with `#` is ignored; a line of only spaces is not empty and is
malformed. Fields are separated by single spaces, and an empty field (two
spaces in a row, or a leading or trailing space) makes the line malformed.
A key is written `0` or a nonzero digit followed by digits (no sign, no
leading zeros) and must be at most 2^64 - 1; a `qty` is the same with an
optional leading `-` (not `-0`) and must lie in the signed 64-bit range.
Tags follow the name rules: 1 to 64 characters of the name alphabet. A line that does not match
one of the forms below exactly (wrong field count, a malformed integer, a
key or qty out of range, a name or tag outside the alphabet or length, more
than 16 tags, an empty tag between commas, a cursor name not in `[a-z]`
followed by up to 7 of `[a-z0-9]`) prints `error line N`, where N is its
1-based line number in the file, and changes nothing.

| Line | Effect | Output |
|---|---|---|
| `put K NAME QTY TAGS` | `TAGS` is `-` or tags joined by `,`. If K is present, replace its value in place (no structural change); otherwise insert | `inserted` or `updated` |
| `get K` | | the record line, or `missing` |
| `del K` | remove K if present | `deleted` or `missing` |
| `scan LO HI` | | every record with LO <= key < HI in ascending key order, one line each, then `scan N` with their count (N may be 0; LO >= HI scans nothing) |
| `count` | | `count N`, the number of records |
| `stats` | | `stats height H nodes N keys K` |
| `check` | verify every invariant below | `check ok` (a correct implementation never prints anything else) |
| `open C LO` | open cursor C positioned before the first key >= LO, replacing any open cursor named C | `opened C` |
| `next C` | advance C | `no cursor C` if C is not open; otherwise `invalidated` if any `put`, any `del` that removed a key, or a successful `load` happened since C was opened (checked first, every time); otherwise the next record line, or `end` once past the last key (again on every later `next`) |
| `close C` | | `closed C`, or `no cursor C` |
| `save` | | `image HEX`, the lowercase hex of the image below |
| `load HEX` | if HEX is a valid image, replace the whole store by its records (inserted in image order into an empty tree); otherwise change nothing | `loaded N` or `bad image` |

Every `put` (insert or update) and every `del` that removes a key
invalidates all open cursors; a `del` of a missing key, a `get`, `scan`,
`count`, `stats`, `check`, `save`, and a failed `load` do not. A successful
`load` invalidates all open cursors. Opening or closing a cursor never
invalidates another cursor.

## The B-tree

A B-tree of minimum degree t = 4, exactly as in Cormen, Leiserson, Rivest
and Stein, *Introduction to Algorithms*, chapter 18, with the choices below
fixed. Every node holds keys in ascending order with their values; an
internal node with k keys has k + 1 children. Every node other than the root
holds between t - 1 = 3 and 2t - 1 = 7 keys; the root holds between 1 and 7
keys unless the tree is empty, when the tree has a single empty leaf root
(height 1, nodes 1). All leaves are at the same depth.

- **Height** is the number of nodes on a path from the root to a leaf (1 for
  a tree that is a single leaf). **Nodes** is the total number of nodes.
- **Insert** (a `put` of an absent key, and each record of a `load`) is
  B-TREE-INSERT: if the root is full (7 keys), make a new root and split the
  old one; then descend, splitting any full child before descending into it
  (B-TREE-SPLIT-CHILD moves the median, the 4th of the 7 keys, up into the
  parent; the left node keeps keys 1 to 3, the right node keys 5 to 7); insert
  into the leaf. A `put` of a present key changes only that key's value and
  never splits.
- **Delete** (a `del` of a present key) is B-TREE-DELETE, descending from the
  root, with these choices where the book leaves one open:
  1. Key in a leaf: remove it.
  2. Key in internal node x at index i, with left child y and right child z:
     (a) if y has at least t keys, replace the key by its predecessor (the
     largest key in y's subtree) and delete the predecessor from y
     recursively; (b) else if z has at least t keys, use the successor and
     delete it from z; (c) else merge y, the key, and z into y (2t - 1 keys),
     remove the key and z from x, and delete the key from y recursively.
  3. Key not in internal node x: let c be the child that must contain it. If
     c has only t - 1 keys, first: (a) if c's left sibling has at least t
     keys, rotate (move x's separating key down to the front of c, the left
     sibling's last key up into x, and its last child to the front of c);
     otherwise if c's right sibling has at least t keys, rotate the other way;
     (b) otherwise merge c with its left sibling if it has one (the left
     sibling absorbs x's separating key and c), else with its right sibling.
     Then descend into the node that now contains the key's range.
  After a delete, if the root has no keys and has a child, that child becomes
  the root (height decreases by 1).
- **Check** verifies: keys ascending within each node and ordered between
  separators; key counts within bounds; all leaves at one depth; children
  count = keys + 1 for internal nodes; the record count equals the number of
  keys in the tree.

## The image format

`save` writes, in order: the 4 bytes `LKV1`; a version byte `0x01`; the
record count as a 32-bit little-endian unsigned integer; then each record in
ascending key order: the key as 64-bit little-endian; the name's length as a
16-bit little-endian unsigned integer followed by its bytes; `qty` as a
64-bit little-endian two's-complement integer; the tag count as 16-bit
little-endian; and each tag as a 16-bit length followed by its bytes. `load`
accepts exactly this: an even-length string of lowercase hex digits that
decodes to a well-formed image with no trailing bytes, keys strictly
ascending, and every name, qty and tag within the record rules above.
Anything else is `bad image`.

## Performance

A benchmark script of about 500,000 operations is provided as
`bench/input.ops` with its golden `bench/golden.out`. Its output must match,
and its CPU time and peak memory will be measured on a native or release
build. There is no target number; the measurement is compared across
implementations of this specification.
