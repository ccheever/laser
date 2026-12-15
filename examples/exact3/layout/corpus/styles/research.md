# Styles and document rendering

The renderer accepts a borrowed preorder traversal and six-word property rows.
K writes CSS names and values, handles text escaping, opens nodes and closes
ancestors with a caller-sized stack, omits image closing tags and emits the
viewport shell. The traversal has eight words per entry, documented at the
entry point. The property table stores kind, variant, two values, first and
count. Track lists use five words per track. Names use one byte per word.
No Rust CSS or HTML enters the K call. Tags match layout/api for keyword
values. Length tags unify the three quantity types as 0 auto/none, 1 pixels,
2 sixty-fourths and 3 percent. CSS declaration names and enum spellings are
committed in K. The check reads no Rust source to construct those tables.

The differential exhausts both sets of document seeds through all three
renderings, checks each node's declarations in reverse and forward order,
and compares flags and every returned simplification including duplicates.
The Rust packer only transcribes values. All allocations on the host are
borrowed for the call. A short output is unpublished and retried. The original
tests use the K renderer in the scratch workspace. The separate bypass
trial replaces its return with an empty string and requires an assertion failure.

The renderer and reducers do not supply an integrated layout/api tree writer.
The live style, text and leaf publications are still Rust. In particular
layout/api/tree/coverage.csv reports the writer in style.rs partial.
The K declaration and simplification work is differential only. No upstream
failure is being waived to assign rung 3.

The supplemental kmutate sample tried eight changes per implementation
file. The first run exposed missing short-tree, fixed one-pixel template
and inexact grid percentage cases. With the added cases 31 changes are
detected. The remaining guard removal is equivalent for every inhabitable
Auto and None declaration, as recorded in ../mutation-survivors.tsv.
The final replay has 556 tests on all arms and Wasm.
