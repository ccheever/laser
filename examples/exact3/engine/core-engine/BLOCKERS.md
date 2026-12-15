# Core engine

## Rung 3 fails on stock Exact3 at fa6a2bcc

Run `cargo test --offline --locked -p exact-core-engine --test contract`.
Stock and the scratch adapter both report this diagnostic.

```text
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
  |
1 | exact_core_plan::Links {
  | ^^^^^^^^^^^^^^^^^^^^^^ missing `clipboard`
```

Links in engine/core-plan/src/lib.rs now has a clipboard field. The pinned
fixture in core-link lacks it. The lane cannot repair that pin. The diagnostic
run calls exact_core_link::emit in scratch and replaces only the external
fixture there. This is separate from results with the unmodified fixture.

## Limits on full replacement

The coordinator assigns the 19 other groups in GROUPS.tsv. They account
for 112 files, including all dedicated test files. Five groups are
independently ready and 14 need earlier groups. They remain open. No
other group is counted as ported or marked blocked by a compiler issue.

* build.rs has a bounded JSON image from the schema port. The reader's
  depth limit is 64. Rust panic text and the full serde_json input domain
  remain outside the comparison. K decides requests, completion, capacity,
  configuration, emission and whether the file can be written.
* border.rs needs the actual core-plan paint reader and lookup of parent
  sites and plan literals. Those lookups and writes to the Rust scene
  container remain in the adapter. The vector side constructor is not
  selected in the default Cargo product. A compiled probe exercises
  resolution, raster tint and development diagnostics.
* stacking.rs needs the same live reader. The K index borrows physical
  storage. Rust still supplies the backing Vec, Rc counter identity and
  map conversion into scene sides. In the merged core-plan coverage,
  src/paint.rs, src/code.rs and src/sites.rs are untouched. Local K
  predicates are listed in research.md. Retained slot edits and the
  actual reverse traversal have independent oracle comparisons.

These are coverage limits. The pinned fixture is the observed failure
of the integrated check. Publication, caller lifetimes and unported
test subjects need their assigned writers before crate-wide replay.

## Friction

The compiler's sibling import lets a native consumer import CeStackInput.
An imported function still needs fields or slices in place of a row.
The declaration file is copied once into the scratch sibling directory.
The alternative wanted is a checked function taking the same CeStackInput
that both callers have imported.

The engine forbids unsafe code. Generated Rust bindings necessarily contain
unsafe calls. A scratch path dependency holds the compiler output and static
link directives, preserving the engine's prohibition. The initial Rust
probe failed with E0514. Resolve rustc from the Exact3 checkout.

### Passing stacking inputs to visit

Rust passes a whole Inputs to Stacking::visit in src/stacking.rs.
The smaller equivalent below fails at dc92ac9b. The tested implementation
uses ce_stack_pack(flags, z) with scalar fields of the shared record and
joins private helpers for the end-to-end build. An imported function
taking an imported row would preserve its type.

```text
// test.lsrk
pub record Row:
	value: u32

// add.lsrk
from "test.lsrk" import Row

pub fn get(row: Row) -> u32:
	return row.value

// use.lsrk
from "test.lsrk" import Row
from "add.lsrk" import get

@export_abi
fn test_ce_row() -> bool:
	return get(Row(value:7))==7
```

```text
$ laser test use.lsrk
use.lsrk: K line 2: [LSR0203] public symbol add.get cannot be imported into K because argument 1 is neither a scalar nor a slice
```

### Target builds and whole-record results at 378c10b8

In addition to the parameter restriction above, a reader returning an
Inputs row cannot expose a record result between files. The following
uses test.lsrk from the previous example.

```text
// make.lsrk
from "test.lsrk" import Row

pub fn make(value: u32) -> Row:
	return Row(value:)

// caller.lsrk
from "make.lsrk" import make

@export_abi
fn test_ce_make() -> bool:
	let r=make(3)
	return r.value==3
```

```text
$ laser test caller.lsrk
caller.lsrk: K line 5: [LSR0102] unknown K function `make`
caller.lsrk: K line 1: [LSR0203] public symbol make.make cannot be imported into K because its result is not scalar
```

ce_stack_read returns a packed scalar. A record result preserving
the field types would remove the encoding. On the new compiler the
earlier argument probe gives the following full diagnostic.

```text
use.lsrk: K line 6: [LSR0102] unknown K function `get`
use.lsrk: K line 2: [LSR0203] public symbol add.get cannot be imported into K because argument 1 is neither a scalar nor a slice
use.lsrk: K line 1: [LSR0202] unused import `Row` from module `test` (Go/Roc hygiene rule)
```

Even a row used only within one consumer needs the standalone join
for explicit target builds. The desired behavior is the same import
graph as the default native build.

```text
// view.lsrk
from "test.lsrk" import Row

@export_abi
fn test_ce_row() -> bool:
	let r=Row(value:7)
	return r.value==7
```

```text
$ laser build view.lsrk --lean --release --target=native64
--target requires a standalone K or Beam source file
$ laser build view.lsrk --lean --release --target=wasm32
--target requires a standalone K or Beam source file
```

### Single-precision arithmetic

The shared silent-findings audit identified the subtraction and division
in src/border.rs. The direct K expression was (v-0.33)/v. The native
intermediate can stay double. paint/inset.lsrk now binds cut as f32 and
over as f32 before dividing. Literals in the other arithmetic expressions
are typed locals too. The desired behavior is binary32 for all operations
in a typed f32 expression.
