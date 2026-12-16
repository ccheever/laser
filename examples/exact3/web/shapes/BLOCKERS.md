# Web shapes

## Friction

K needs an explicit unit return type for a writer. A declaration like
`fn put(edit p: i64):` produced `K line 5: expected a function name and return type`.
Use `fn put(edit p: i64) -> unit:` for the cursor update. No compiler change needed.

### Sibling run cutpoint

The first stable-order scan of web/src/shapes.rs used

```
while end<order.len and web_shapes_same(a:, e:, t:, lhs: order.at(end-1), rhs: order.at(end)):
    end+=1
```

The release static library reported
`Lean certify gate failed on \`shapes\` (287 residual site(s)): web_shapes_read (function 30) failed Lean cutpoint check`.
The joined unit built after naming the loop bound and previous index
and moving the predicate to an early break. The changes were tested
together. I have not isolated which expression lost the proof. I would
like the diagnostic to identify the expression. See LLP 0037.001.


### Lending endpoints

The first activation rewrite passed an owned Arena[u32] to the
hook writer with `ends.as_slice()`. The compiler reported
`replay.lsrk: K line 1065: [LSR0107] unknown Arena method \`as_slice\``.
The byte arena does lend its initialized extent. For the seven fixed
runtime hooks a single section takes at most six substitutions, hence
14 endpoints including the initial zero and source end. A local
FixedArray[u32,14] with a checked count works. The input and output
storage still scale with the source. I would like numeric arenas to lend
the same way as a byte arena. No compiler change is required here.

### Borrowing a typed arena on 335a4d45

I tried sites.as_slice() to publish Arena[WebShapesSite]. The compiler
reported `[LSR0107] unknown Arena method` for `as_slice`. The table writer
now takes the arena on loan and reads sites.at(i). A shared read-only
slice of the populated prefix would avoid declaring an edit in this
reader. The comparator parameter in cache.lsrk needs labels for both
Slice[u8] inputs. The first unlabeled attempt produced
`[LSR0105] name every operation input for a named, repeated or four-argument signature`.

### Field sizes

The earlier draft cap in the two complete rows was real. Long lists
can exceed a u32 output slice even with empty field values. The bridge
now pulls numbered pages for lists, curried arguments and request
streams. Each page contains whole handles. The caller retains all
wide payloads and the final String. Cases near and above 2^32 seek to
the relevant window directly. The check does not allocate a 4 GiB
String. The separate metadata slice still has u32 addressing. The
partial rows still need support for wide input stores such as a whole
plan value or a Markdown content cache. The JSON and baked entry writers
now use handles for large opaque fields.

### JSON scratch

A local Arena[u32] did not accept as_mut_slice on 3214567e (LSR0107).
The parser takes an editable word slice. web_shapes_literal uses 4096
fixed words and the host lends a dynamically sized tape to the same
K writer for larger inputs. A mutable loan of the initialized u32
elements would avoid the separate large-token ABI. Boundary probes
cover 4095, 4096, 4097 and 32768 bytes and an undersized tape.

### Binding records and the plan reader

The new plan records import collides with the private PlanBytes joined
from bindings/vendor/plan/types.lsrk. See oracle/failures/adapter-3214567e.txt.
The linked check builds row/project.lsrk as another K module, using the
plan owner's shared record definitions without changes. A shared module
for the old bindings projection would let the two consumers use one
PlanBytes declaration.

## Remaining ownership

These are missing dependency operations and shared state, not compiler
errors. Run `./repro/check.sh` from web/shapes. All three K probes
passed in native O3, ASan/UBSan and Pilot. The Cargo URL control printed
`IPv6 references differed at URL resolution`. The shares below count
inclusive Rust source ranges that still mix K and Rust or depend on the
missing owner. They include declarations and comments and are not
fractions of the algorithm executed by Rust.

### web/src/shapes.rs

The missing capability is a **plan-owned projection of the site record**
with its binding identity, literal value and update indices. See
[repro/shapes.lsrk](repro/shapes.lsrk). Two adjacent candidates yield
the same indices. A previous skipped binding changes the runtime ID and
therefore the data bytes. A candidate index alone cannot publish the
right ID. The joined bindings query surface has no runtime_id entry
and the linked unit has no plan-to-indices adapter. The derives group
has web_derives_indices for an already computed selection, sorted reads
and reached slots. This unit still needs those inputs from the plan.

The shared plan adapter now supplies the flat tables. K indexes child
chains, checks visible regions, finds Press handlers, excludes dialog
rows and compares arities. K parses literal expression bytes and writes
the signature, record and group JSON. Rust still provides expression
outputs, binding and slot IDs, ownership facts and storage for
published bytes. K now walks list ancestry and owns the sorted
action/body index. Rust keeps its opaque byte string between calls.
The input state and key still have to fit one u32 byte slice. The original
script guard remains required by sanitize_tests.rs. See
oracle/failures/first-lint.txt. Mixed regions include 160–165, 194–213,
232–272, 290–292, 306–318, 350–354 and 417–423. These ranges
cover 95 of the 634 lines. The plan adapter also lends the column and
router metadata needed by K.

### web/src/markup-row.rs

The missing capability is **an authored reader tied to the source map
and its plan generation**. [repro/markup-row.lsrk](repro/markup-row.lsrk)
holds the projection, key and span constant. Changing only the component
property fact switches acceptance to a public refusal. The parser slice
under contract/syntax does not supply this group's parse_source tree
with the matching component, member and span identities.

Rust still obtains compiled source text and caches the syntax tree,
links derive answers to sites, converts them with Value::to_bytes and
stores document payloads, diagnostics and activation maps. The shared
plan reader caps nesting at 64. The linked adapter cannot pass deeper
live values through the cache format. K now owns field paths, list and
source validation, first errors and exact_data_seam key encoding. K owns one composite site and source index. Rust retains the
parsed documents behind the original borrowed Content references. K orders admission, error, removal and
table writes. The affected ranges are 14–35, 69–96, 168–222, 278–301,
327–343, 429–437, 455–477, 490–504, 528–549 and 579–589. Those ranges cover 226 of 589 lines.
The source comes from compiled_sources. No filesystem
read was substituted for that operation.

### web/src/markup.rs

The missing capability is **general URL resolution with the pinned
url::Url semantics**. [repro/markup.lsrk](repro/markup.lsrk) and
[repro/url.rs](repro/url.rs) use the same two IPv6 references. The K
sanitizer accepts both. The original URL join rejects the invalid host.
K now owns trimming, atom refusal, the policy check through the sanitize
group, plain relative references, authority-free lowercase contact
paths and final scheme selection. K also packs the role and style
flags together with the formatted IEEE metrics. The join at 232–233 still requires
Rust (2/297 lines, 0.7%). Including the plan and binding boundary at
130–184 gives 57/297 affected lines (19.2%). The caller still supplies
the lowering result and fixed value and records links through the
publisher. The URL join is the unresolved external parser.

The sibling URL services have different admission rules. The loader
accepts only same-origin aliases. The fetch service rejects userinfo
before parsing. Run `./repro/check.sh` and `./repro/fetch.sh` in a
checkout with engine/core-fetch. The markup policy admits both
`https://user@example.com/` and `mailto://user@example.com/`, and
the pinned Rust join accepts both. Fetch rejects the HTTPS authority.
Even calling its private fetch_parse directly on the mailto reference
returns zero, while deleting `user@` returns four (opaque origin).
The first probe build used the reserved binding `out` and failed with
`[LSR0002] expected binding name`. Renaming it to `buffer` let both
checks run on all three engines. The fetch probe checks that dependency
boundary only. It does not contribute to the group's coverage.

## Integration

The brief prohibits installing the missing playwright-core dependency
and changing other groups or stock fixtures. Preserve full-suite and
stock outcomes separately. See REPORT.md and oracle/failures for the
gate status. The regression gate compares failing test names, panic sites and
first diagnostic lines on stock. Rung 3 still requires clean Cargo
results for both packages.

### Mutation of a function parameter call

In a copy of writer.lsrk, replacing the only content-index call by an
early return produced the following diagnostic.

    fault.lsrk: K line 584: [LSR0105] `web_shapes_content_index` needs a concrete call with a named K function

The mutant now inserts the early return ahead of the original call.
The callback is still monomorphized. The Wasm test must run and return
wrong bytes. A compilation error cannot satisfy the fault check.
