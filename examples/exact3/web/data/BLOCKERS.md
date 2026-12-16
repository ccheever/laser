# Web data

## Friction

Count::run in web/src/app_data.rs iterates UTF-16 without allocating.
The imported decoder loses its effect proof. With base snapshot 006
text.lsrk next to this file, the original loop had this call pattern.

```
from "text.lsrk" import base_scalar
@export_abi
pub fn web_data_count_run(text: Slice[u8]) -> u64:
	facets no_gc, fuel
	certify no_alloc
	return base_scalar(s: text, at: 0)
```

The full build reported "Lean certify gate failed on `webdata` (22 residual site(s)): web_data_count_run failed certify no_alloc".
Verify traced K_ALLOC_IMPORT to text.base_scalar. I joined the unchanged
source and retained certify no_alloc. I would like to use the import and
carry its verified allocation effect.

Wasm initially gave "clang: error: unable to execute command: posix_spawn failed: No such file or directory".
Clang seeks a versioned wasm-ld. check.sh points the scratch name at the
pinned Rust toolchain linker. No system changes.

The two direct length-prefixed writes in evaluate.lsrk failed Lean
with "webdata.function 94 failed Lean cutpoint check" and
"webdata.function 96 failed Lean cutpoint check". The direct form was
`for i in 0..<request.len: cache[at+4+i]=request[i]` following a guarded
four-byte length write. Factoring these into web_data_length and
web_data_copy passes. The direct form would be preferable with an
identified loop obligation.

## Tool dependency

The stock app_data::esm::local_ts_calls_bind_per_root_and_keep_import_aliases
test fails before local bundling. See oracle/failures/stock-app-data.txt.
EXACT_TS_TOOLS_DIR lacks the pinned bin/esbuild and tsc. Neither command is
on PATH. No installation or network fallback is authorized.

Additional friction with private tests for fold in web/src/app_data.rs
and digest length in web/src/app_data_rust.rs follows.

```
fn sample(edit digest: Slice[u8]) -> u32:
	return digest.len
pub fn probe() -> u32:
	var dst: FixedArray[u8,64]=fixed_new()
	return sample(edit digest: dst.as_mut_slice().take(63))
```

The original call produced "[LSR0105] argument `digest` of
`web_data_rust_specialize`: expected `MutSlice[u8]`, found `Slice[u8]`".
I used a second shorter array. A mutable prefix preserving the loan
would express the capacity test directly.

## Friction with the digest length

In the grouped framing loop from app_data_esm.rs,

```
fn shift_count(n,j: u32) -> u64:
	return as_u64(n)>>(56-8*j)
```

mixing a 64-bit shift expression with the 32-bit loop index in the
original gave "[LSR0105] binary operands have different integer types:
`u64` and `u32`". The deployed form computes
`let shift: u32=56-8*j` before `as_u64(n)>>shift`. A diagnostic that
points at the inferred width on the offending subexpression would help.

The updated lead join normalizes production indentation. Appending a
tab-indented test to a two-space module produced "K line 5290: mixed
indentation. Use one tab or two spaces per level throughout the file".
The harness follows the join's rule on generated tests. No compiler
change is needed.

## Integration and repository checks

The required offline harness denies Internet sockets. Some unassigned
browser and delivery tests attempt them. Additional web tests fail on
publication hashes, byte caps, source anchors, browser or JS behavior,
drawing diagnostics, list counts and script parsing. The check outputs
live under data/oracle/failures. The combined npm gate exhausted its
60-second budget on the shared machine. See REPORT.md for the separate
constituent checks and the current Cargo results.

## Remaining capabilities by Rust file

Each reproducer exercises an unavailable input or provider at the K
boundary. These are executable dependency examples. No current compiler
failure is implied. Line counts identify the Rust spans that depend on
each missing capability, including any partial subroutines inside them.

* app_data.rs needs a K settlement and plan-builder transaction. Lines
  198–217 and 256–397 cover 162 of 402 lines (40%). See
  repro/settlement.lsrk. The empty table cannot supply the settled
  answer needed before validation and page-key rebuilding. The adapter
  also still calls the Rust lowerer for the argument body.
* app_data_types.rs needs a K provider of publication signatures and
  their TypeScript check. Lines 18–32 and 44–71 cover 43 of 72 lines
  (60%). See repro/declarations.lsrk. The checker requires generated
  declarations even when the captured input map contains valid app.ts.
  Tools::resolve, SourceMap::publication_declarations, input lookup and
  check_collected still use Rust. K constructs
  the warning, input refusal and checker error with exact-diag.
* app_data_rust.rs needs a complete K evaluator exchange codec. Lines
  69–87 cover 19 of 153 lines (12%). See repro/evaluator.lsrk. A
  successful process still requires decoding the binary suffix and
  transferring the accepted plan to the publication owner. The plan
  group has a Format-7 codec. This join has no path from its decoded
  rows to a live, settled web plan. K reads the digest and ordinary
  refusal fields, including extras and sequence input. Rust retains
  Plan::encode and Plan::decode, serde_json error rendering, packed
  toolchain discovery and provenance lookup. K constructs the refusal record.
* app_data_rust_plan.rs needs a K Contract bake runner that schedules
  requests against a settling plan. Lines 110–143 and 369–414 cover
  80 of 414 lines (19%). See repro/bake.lsrk. Type checking of canonical
  wire values now uses the plan group's K implementation. Rust keeps
  the public set carrier, in-memory values beyond wire limits,
  diagnostic formatting and the host callback. K now stores the
  wire answers and builds the selected source and type tables. The plan view now uses
  the active group’s K implementation for resource input spans.
* app_data_esm.rs needs a K TypeScript syntax and lexical binding graph.
  Lines 254–788 cover 535 of 1,330 lines (40%). See repro/modules.lsrk.
  The same identifier Date can be a parameter or an ambient reference.
  A name list cannot distinguish them. OXC still supplies parsing and
  scope, and Rust owns the import graph, local package bundling, export
  set and assignment to the plan. K now builds the input and asset maps
  and merges assets through WebFile. The file host executes I/O under
  K request control.

## Tests outside the data entry points

In app_data_tests.rs the simultaneous page and stream rejection
(lines 303–309, 7 of 428 or 2%) calls live Replies::read. A data-only
adapter cannot intercept this owner's decision. In authored_data.rs,
the dataset formatter case alone (lines 57–74, 18 of 1,214 or 1.5%)
requires the dataset writer. The invalid manifest and browser paths
also need other groups. Neither test file qualifies as replayed.

## Friction with request dispatch

An earlier request loop used `elif operation==5 or operation==8:`
after a one-line if. The compiler reported "K line 16: invalid assignment
target". Separate guarded if statements now express the branches. A
diagnostic identifying the unsupported elif would have saved a retry.


The per-file mutation join used to stop a function at a blank line.
Two unchanged vendored functions then appeared to fall through with
no result. Removing blank lines in the scratch definition scanner
keeps the full bodies. See oracle/failures/probe-values.txt and
probe-requests.txt for both failed attempts.


## Friction with the published diagnostic module

Linking a second full static library produced duplicate native symbols
for laser_base_validate and laser_base_encode_scalar. Importing the
owner's module directly then reported a shared type conflict at
base_Decimal. The first bridge isolated those names in scratch. The
shared Diagnostic record published in aa4e82d684 resolves both problems.
The vendor link now imports only the shared K module. The provider
stores ranges. The checker still needs a local K calculation to turn
one-based byte positions into Unicode columns.

A local slice binding cannot switch between a borrowed id and static
text (LSR1013). Selecting which bytes to append before constructing
DiagnosticText expresses the choice without rebinding any slice. I
wanted a single let with a conditional expression over borrowed slices.

A diagnostic test kept an immutable prefix of dst while lending dst for
the next call. The compiler correctly rejected the alias with LSR1003.
Reading each prefix inline fixed the test. All five interrupted runtime copies were replayed individually after
that change. Four failed a named test and the other edit was equivalent.

## Second audit

The old pull decoder materialized each ignored value. Its fixed parser
state refused valid deeply nested extras and its value decoder validated
bytes that Rust skips. The new K scanner reuses the caller's key buffer
as a stack of closing delimiters. A base operation that skipped a single
value from the current key, with the exact IgnoredAny escape rules,
would avoid assigning the two pull cursor words locally.

K still takes contiguous slices with a u32 length. Growth of the
argument encoder and list diagnostic buffers now saturates at u32::MAX
and oversized output estimates are capped there. A single larger
field, plan table or generated document still needs a streaming
interface. No result above the ABI limit is claimed.

Five historical kmutate replacements of the range separator generated
invalid K. The review controls exercise legal first-iteration omissions
at all five sites. New sweeps spell a proposed inclusive upper bound as
an exclusive bound plus one in the mutation copy and record the actual
source. No compiler error is counted as a rejected test.
