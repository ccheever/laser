# Contract syntax tree study

## State and part attributes

Captured the state and part inputs from a scratch copy of the Rust tests,
deduplicated them, then linked the untouched reference for answers. K
validates UTF-8 before construction. A short buffer leaves all bytes
unchanged. The state separator is a byte offset into the input. The first
slice passed 77 vectors, one private refusal test, two mutations and four
Wasm calls. Results in the first baseline below include call overhead.
No per-call heap storage in either splitter. Both borrow the same literals.
Rust accepts str, K also pays for validation. No integrated speed claim.

~~~csv
state_of 200000 calls per sample, borrowed UTF-8, no heap allocations in either body
round,rust_ns,k_ns,checksum
0,8327272,42446447,429496730380000
1,13186172,48856217,429496730380000
2,8348323,50740788,429496730380000
3,8242214,48237458,429496730380000
4,2074006,52258510,429496730380000
5,7969063,37605082,429496730380000
6,2148639,47676485,429496730380000
7,5001715,47669264,429496730380000
8,8090316,56959282,429496730380000
9,11062852,40876148,429496730380000
~~~

## Spelling and integration

This checkout lacked the unrelated offline JS Git source. The initial
Cargo build reported “can't checkout from 'https://github.com/expo/ibex3':
you are in the offline mode (--offline)”. The harness selects syntax and
validate in a temporary workspace, preserves fixture directories and checks
the reduced lock against the original. Direct macOS linking reported
“Not an int attribute (Producer: 'LLVM23.1.5-rust-1.100.1-stable' Reader:
'LLVM APPLE_1_2100.4.1.1_0')”. Enabling Rust thin LTO on the harness
matches the release workspace and lets rustc consume its own bitcode.

K skips exact spellings, gives ASCII case priority and returns the last
matching index for repeated equal candidates. The Rust adapter gathers the
finite iterable into contiguous bytes and end offsets. This costs a copy
and consumes even a suffix Rust might skip. The three bodies for state
and part and both for spelling are replaced in the integration copy.
The suites passed 167 syntax tests and one validator regression. Spelling
coverage comes primarily from the linked oracle, including random swaps.

## Document and controls

The fixed join is still necessary for CsRow and CsTree with nested fields.
The shared declarations supply IDs and field order. A frozen compact field
table gives the builder a check for each child type, optional, list, enum
ordinal, bool and nonzero integer. Document allocation uses disjoint loans
and a cursor snapshot. The builder writes no suffix on ordinary refusal.
Unlike directory and layout_graph the portable store cannot use Arena.
One range costs two words and one kind byte. A row uses four words plus
eight bytes per field. K owns the logical allocation, the harness lends
the capacity. There is no external motion call in these ten paths.

The control query computes one result per preceding expression, using four
bytes per row instead of recursion. This scans unrelated rows in a large
document. The Rust boundary projects only the relevant subtree and retains
borrowed strings. Its packing cost is outside the splitter baseline. After
the control slice there were 424 vectors and 21 parity tests. Eight faults
were refused. The original suites passed again. The type-only files have
no handwritten Rust methods. Their current evidence is weaker than that
for controls. Runtime row checks need targeted fixtures.

## Collection and vNext metadata

K traverses the declaration-order form table, formats target diagnostics,
selects optional metadata and plans list and map materialization. The adapter
packs already ordered BTreeMap keys and moves values in the returned order.
Equal keys keep the later value. A left app wins. Rust materializes the
public BTreeMap and Vec results. The vectors exercise all 16 collection
form combinations and all seven refinement targets. We use the linked
Rust route-page, hole and app results as exemplars of the three policies.
The other fields have structural policy tests. At this checkpoint 580
vectors, 30 parity tests, 18 seeded faults and both Rust suites passed.

One Rust const caller required the K ROM entry at compile time. The
adapter cannot retain Rust const evaluation for dynamic ABI calls.
The runtime queries use K, including static spelling selection. App
and collection key copies are temporary harness allocations.
