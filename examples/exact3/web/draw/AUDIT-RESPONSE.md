# Drawing audit response

## Round 2 (audit of 549c1a092, verdict REFUTED)

The rows stay where the auditor put the true ones: three sources
`partial` at rung 2, four test or fixture files `replayed` at rung 2. No
row was raised. Every count below was made again under compiler
`3214567e` (`$K_PIN`) and rustc 1.100.1; see [evidence](evidence.json).

### The full check at 3214567e (fe69a115ef)

One `./check.sh` run, 1,692 s, exit 1 by design (F4 below):

- Rung 1: both targets build and verify with Lean, 1,820 approved sites
  and 779 residual checks each; base snapshot 007; 157 declarations.
- Rung 2: 985 Rust rows regenerated from the locked tree and equal to
  the committed ones; 1,015 replay tests pass on native -O3,
  ASan/UBSan and Pilot; wasm32 answers 1,782 calls including short
  buffers; 10,202,010 strict generated comparisons agree (turn 1M,
  layout, module and selection 1,400,670 each, signature 1M, the module
  grammar 1M, manifests, inserts and publications 1M each); 25 seeded
  edits and the 50-fault kmutate sample are refused except
  difference.lsrk:135, which is recorded; the Rust cases replay 113
  distinct pairs from 435 calls, 143 passes per arm, and 226 wasm calls.
- Rung 3: the 21 focused cases and the 7 dependent tests pass; each of
  the 21 K entries, skipped alone, fails a passing case. The web suite
  gives 1,033 passed, 51 failed, 250 ignored over 86 targets: the 50
  stock failures and every_browser_fixture_script_parses_without_a_browser,
  which the check reran on the unmodified tree, where it fails the same
  way (bun's rolldown has no native binding on this machine).
- Edited signatures: 12,990 of 1,000,000 get a different serde_json
  text; no decision differs.

### F1. The reader refused valid drawer modules (drawing_module.rs)

Cause [observed]: `web_draw_types` accepted only a bare `0x60` function
type, and `web_draw_skip_init` did not know `i32.const`, i32 arithmetic or
the `0xfb` prefix inside a non-i32 global. Either made `web_draw_module`
return −3, which the adapter turns into a panic.

Vectors first: 30 new Rust rows in [module_cases.rs](oracle/module_cases.rs)
(harvested from `module::check`): explicit rec group used by `draw_layout`
(E27), `sub final` (E28) and a rec group holding one, struct (E26), array
after two function types (offset 0x12), two-type and empty rec groups,
non-final `sub`, `sub final` with a supertype, a rec group holding a
struct, and three spliced in as raw bytes because `wat` writes `sub final`
without supertypes as a bare `0x60` (explicit `0x4f 0x00`, rec + `0x4f`,
rec + non-final `0x50`), a self-referencing `(ref null 0)` parameter, GC abstract
reference parameters, `i31ref` globals (E31) with `i32.const`, nested
`i32.add/sub/mul` and `global.get`, a mutable `i31ref` at i32 min,
`anyref`/`eqref`/`externref` globals, `(ref null i31)` and an i64-min
constant, and a tag, table and element section. On the committed reader
18 of them fail (`module_527`, `529`–`536`, `539`–`542`, `544`,
`546`–`548`, `555`); the fixed reader passes all 147 module tests.

Fix ([wasm.lsrk](wasm.lsrk)): `web_draw_types` follows
`TypeSectionReader::into_iter_err_on_gc_types` of wasmparser 0.228. Each
recursion group must hold exactly one final function type without a
supertype, otherwise K writes Rust's text, `cannot read drawer module: gc
proposal not supported (at offset 0x…)`, at the group's absolute offset.
`web_draw_skip_init` consumes every constant operator the 0.228 validator
admits ahead of a GC refusal: i32, i64 and float constants, i32 and i64
add/sub/mul, `global.get`, `ref.null`, `ref.func` and `ref.i31`. Struct
and array constructors need a GC type, which the type section already
refused. `any.convert_extern` and `extern.convert_any` are not constant
in 0.228: the Rust vector I first wrote with them came back as a
validator error, so they are not read. The SIMD diagnostic now shares the
same reader-error writer.

Generator (R11): [module_grammar.rs](oracle/module_grammar.rs) encodes
modules in binary from the whole grammar the reader sees (all type forms
above, typed and abstract reference params and results, imports, tables,
tags, memories of every flag, globals of every type with i32, i64,
float, reference, `ref.i31` and extended initializers, the heap among
them at boundary values and with redundant five-byte LEBs, exports of
every kind under the drawer names, start, element, data count, locals,
`draw_layout` bodies with a trailing `nop` or wrong id, the three data
segment forms, and layout and other custom sections at every position).
`./check.sh vectors` runs `bulk modules`: 1,024,073 generated, 24,073
refused by `wasmparser::Validator` and skipped as the adapter would,
**1,000,000 compared on status, pixel flag and every served or diagnostic
byte, 99,312 accepted by both, 900,688 identical refusals, 0 different**.
The check fails on any difference and prints the first input. The same
generator linked against the committed (pre-fix) reader finds 861,884
differences in 1,000,000, the first a −3.

### F2. Heap-base refusals and the read boundary

- N7 (`base>=2147483648` → `>`): vector `module_549`, heap `i32.const
  -2147483648` with 65,536 pages (E01). Beside it `module_550` (heap
  2^31−8, accepted, 117 bytes) and `module_551` (heap −8, refused). The
  N7 edit now fails the first.
- N10 (drop `if flags!=0: v=WEB_DRAW_UNKNOWN`): vector `module_552`, a
  mutable `__heap_base` (E34), and `module_553` the same global immutable
  (accepted). Also an i64 and an `i31ref` heap (`module_554`, `555`) and a
  heap made by `i32.add` of a `global.get` (`module_556`). The N10 edit
  now fails the first.
- N4 (`c.bytes<=4294967295` → `<`): private test
  `test_web_draw_read_boundary` runs resolve and read and commits a
  completion of exactly 2^32−1 bytes (`job[3]` = 4294967295), refuses
  2^32 (−3, job stays in phase 3) and commits 0. The N4 edit fails it.

### The mutation sweep

`oracle/sweep.sh` runs `kmutate FILE --root . --run './check.sh replay'
--max 40` on each of the 16 implementation files (manifest.lsrk and
publish.lsrk are new since the audit) on the three arms, compiler
`3214567e`, each from a frozen clone of a committed revision.
Each file got 40 seeded faults (bytes.lsrk has 28 sites in all); the
TSV of the last sweep of each file is in
[oracle/sweep-results](oracle/sweep-results). A file edited after its
sweep was swept again (signature, difference). The sweep replays the
vector kinds that exercise the file (oracle/audit.py groups); every
survivor was then rerun against the full replay with
`tools/mut1.py` before it was classified. Survivor reasons are in
[mutation-survivors.tsv](mutation-survivors.tsv).

| File | Seeded | Refused | Survived | Now refused (new vector or test) | Equivalent | Disclosed, untested |
|---|---:|---:|---:|---:|---:|---:|
| bytes | 28 | 27 | 1 | 1 | 0 | 0 |
| turn | 40 | 40 | 0 | 0 | 0 | 0 |
| form | 40 | 38 | 2 | 2 | 0 | 0 |
| layout | 40 | 35 | 5 | 3 | 2 | 0 |
| signature (first sweep) | 40 | 36 | 4 | 1 | 2 | 1 |
| signature (after its edit) | 40 | 35+1 timeout | 4 | 2 | 1 | 1+1 timeout |
| difference (first sweep) | 40 | 33 | 7 | 7 | 0 | 0 |
| difference (after its edit) | 40 | 38 | 2 | 0 | 1 | 1 |
| writers | 40 | 40 | 0 | 0 | 0 | 0 |
| wasm | 40 | 31 | 9 | 1 | 7 | 1 |
| module | 40 | 38 | 2 | 0 | 2 | 0 |
| assets | 40 | 30 | 10 | 0 | 9 | 1 |
| carrier | 40 | 36 | 4 | 1 | 2 | 1 |
| projection | 40 | 35 | 5 | 4 | 0 | 1 |
| selection | 40 | 33+1 timeout | 6 | 5 | 1 | 0 |
| effects | 40 | 32 | 8 | 8 | 0 | 0 |
| manifest | 40 | 37 | 3 | 3 | 0 | 0 |
| publish | 40 | 33 | 7 | 4 | 2 | 1 |

"Equivalent" means the changed program gives the same answer on every
input in the entry's domain; for wasm and module that domain is modules
wasmparser validated, as the README states. "Disclosed" means the
programs can differ but no test reaches the case: out-of-space branches
of unbounded scratch arenas (they fail only on memory exhaustion), the
exact 2^32-1-byte stored map in publish.lsrk, and one malformed table on
web_draw_selected mode 0 that no host sends. The sweeps found three
wrong answers, each fixed after its Rust vector was harvested:
an ignored field's trailing comma (serde_json says "expected value" or
"key must be a string", K said "trailing comma"), a third element of the
legacy signature array (serde_json says "trailing characters"), and a
last LEB byte of 0x40 had no vector (K was right; now pinned). They also
found that out of space inside a legacy list is reported as the ListItem
diagnostic; that needs memory exhaustion and is disclosed, not changed.

### Item 3, any checkout

`check.sh` and the scripts it calls name no lane and no absolute path:
tools and trees come from `LASER`, `LASER_LEAN_CHECK`, `RUST_TREE`,
`CARGO_TARGET_DIR`, `LASER_CACHE_DIR`, `K_PIN` and `EXACT3_PIN`. All K,
the vectors and the tests are committed; `./check.sh k` with `RUST_TREE`
unset built both targets with Lean and passed 1,015 of 1,015 on three
arms (rerun at fe69a115ef).

### Update 6

The remaining partial rows exist because of external work, not because
Rust keeps storage or a callback: wasmparser's general validation, the
Contract compiler and SourceMap, serde_json's diagnostic texts and the
host's resolve and read. Shared records, borrowed arenas and function
parameters do not move any of these, so no row changed for them.

### Not changed

- F3 (signature diagnostic texts) stays disclosed in the two rows; the
  full check still counts it as a failure. The million-input edit study
  now finds 12,990 different texts (32,835 before), no decision differs.
- F4: the full `./check.sh` still exits 1 by design while the stock web
  suite fails and signature texts differ; each stage asserts on its own.
- `web_draw_selected` still maps a `false` from the verifier to −1. That
  `false` only arises from arena exhaustion inside K; no input in any
  stream reached it.

## Round 1
The [seven rows](coverage.csv) stay at rung 2. Three sources are
partial and four test or fixture files are replayed. The changes address
the audit of ac4d811f0. The independent recheck belongs to the coordinator.

### F1. Obsolete arguments

The Rust oracle calls Drawings::read on a checked call to d(1). The
manifest includes the reported row with wasm a.wasm, args [] and one
page. It also covers null args and a missing wasm key. The resolver
panics if the reference proceeds past admission. Three request vectors
compare the error bytes, including the 77-byte refusal. A private test
passes the typed fields through web_draw_manifest and web_draw_file
and checks that no resolve is requested and no credit is spent. The
targeted M7 edit removes the step-one guard.

### F2. Drawer ABI

The [Rust module cases](oracle/module_cases.rs) now exercise wrapping
addition of −1 and 9 with eight data bytes and heaps 8 and 16, wrapping
multiplication and subtraction, explicit memory zero with data ending
at 12, and nonliteral heap initializers using addition or global.get.
M6, M8 and M12 target these decisions. The checked-add edit traps on two
vectors. Heap 12 targets the alignment edit M13. M14 makes no difference
on a well-formed memory with no maximum. A private framing test supplies
an extra limit after flag zero so the reader must reject it directly.
The strict module generator now uses eight templates. General instruction
validation still runs in Rust and can change which error comes first.

### F3. Containment

The host resolves the path and frames the encoded bytes of each app and
file component. web_draw_path checks for a prefix of whole frames and
supplies the containment bit to the file job. Nine Rust strip_prefix
cases include equal paths, a shorter file path and a sibling with a
shared string prefix. The trace requires web_draw_path. The host still
provides components, constructs the provenance key, performs reads and
checks read capacity. See the [interface](README.md) for other host work.

### F4. Linked comparison and reproducibility

verify_trace requires the stock control and failure summaries for failed
web targets. Both the main check and the retry recorder require
`only_linked == []`. Adding an extra_case_failure to a scratch copy of
a failure log triggered the assertion. This comparison does not permit
any failing suite to pass. The focused run also skips each observed K
entry independently and requires an actual failing Rust test with the
skip marker. The binding digest omits the generated comment header with
the checkout revision and build path. Two different build directories
gave the same SHA-256 over all Rust attributes and bodies.

### F5. Malformed signatures

The new vectors first reproduced the discrepancies. The K reader now
matches Rust on the nine added signatures through both Layout::verify
and module::check. They cover versions −1 and 2^32, the stray 0 after
Number, string and map variants, lone high and low surrogates, an unknown
scalar and the previous nested short record. This fixes specific cases.

**The serde_json diagnostic texts for malformed signatures differ.**
The coverage notes, lane blocker and [failing example](repro/README.md)
now describe that wider limit. The reviewer's generator found 38,122
text differences. The separate one-million-input stream in oracle/bulk.rs
found 32,835 text differences and no decision differences. These are
different samples. The full check records the first disagreement and
counts the mismatches as a failure. The strict generated comparisons
remain separate.

### F6. Site width and frame bounds

The old site type failed to compile the new large-site vector calls.
Both scope and children now take u64. The adapter passes the entire site,
and Node uses BigInt. Rust formatting supplies expected bytes at 2^32−1,
2^32 and u64::MAX. File and frame lengths remain u32. A larger file is
refused and wire::count can panic on a larger count. The simulated large
read remains a failing check until publication can handle chunks.

### Recheck

On compiler 91ed8193, the committed 583 vectors and 21 private tests
passed on all three arms with RUST_TREE unset. The full check regenerated
the vectors from the locked Rust tree, compared their bytes and passed
the same tests. It rejected 23 targeted mutations including M6, M7, M8,
M12, M13 and M14. The [kmutate sample](mutation-results.tsv) refused all
44 edits across the 14 implementation files. The preliminary sample
accepted four changes. The [history](oracle/mutation-history.tsv) names
the new tests for unrelated numeric manifest keys, invalid tags and
lexer error priority and return value. No sampled mutation remains
unexplained. The sample does not exhaust possible edits.

The linked run passed 21 focused Rust cases and seven dependent tests.
Each of 19 skip trials failed as required. See [the report](REPORT.md)
for full-suite results and [evidence](evidence.json) for the commands,
counts, compiler and Rust pins, binding digest and comparisons.
