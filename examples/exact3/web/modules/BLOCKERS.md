# Web modules

## Friction

The audit's O1 compiler observation reproduces on 3214567e.
Run the following in the group with the lane environment.

    "$LASER" test repro/arena_bound.lsrk --json --native-timeout-ms 3600000

The reduction pushes two records and writes row 2. Pilot reports
arena.set(2) out of bounds (len=2). Native O3 and ASan/UBSan both
return 1. See repro/arena_bound.json. I expected every arm to reject
the out-of-range store. This separate negative compiler reproducer
is intentionally excluded from oracle/repro.py. The real message
projector allocates 66 initialized frames, checks all pushes and
rejects depth 65. The regression vectors include depths 64 and 65.


On 3214567e, web_world_bundle_files originally collected inputs and
wrote addressed assets in one function with two loops. Three local
maps would have required separate storage for each. Two output maps
plus the existing digest computation suffice. Lean reported “993
residual site(s)” and a failed cutpoint at function 97. Moving the
read loop to web_modules_read_files left the same diagnostic at
function 98 with 980 residual sites. Moving the write loop as well
to web_modules_write_files verified. I wanted the two loops in the
owner with a diagnostic identifying the unproved back edge. The
split functions keep ownership and all checks. This is resolved.

The publication index is now the lead's WebFile. I tried validating
paths with bytes.as_slice() in a helper borrowing the byte arena.
Only its owner can lend that slice. The owner now passes a read-only
slice to web_modules_paths_valid. I wanted to borrow the initialized
range in a helper without copying or extending the borrow beyond
the call. The current implementation needs no compiler change.

On 91ed8193 the original numeric host loop in preview.lsrk (0dd962f20)
passed laser test but the native release build reported

    Lean certify gate failed on `webmodules` (448 residual site(s)): web_preview_origin (function 44) failed Lean cutpoint check, web_preview_policy (function 45) failed Lean cutpoint check, web_preview_admit (function 46) failed Lean cutpoint check, web_preview_document_head (function 48) failed Lean cutpoint check

The Rust source is preview.rs url_origin. I wanted to fill the remaining
address octets in a counted loop over a local fixed array. A separate K
reader builds a u64 address and then emits four octets. It verifies.
Shift counts like (4-count)*8 needed an explicit u32 local in the shift.
Prefer a diagnostic on the originating expression to a list of callers.

The reduced loop below failed under that pin. The same repro/octets.lsrk
now builds with 335a4d45. The new compiler reported LEAN 1/11 and
1,152 bytes on wasm32. The older error is retained here for comparison.
Run from the lane root with the lane environment.

    "$LASER" build repro/octets.lsrk --release --lean --target=wasm32 -o scratch/octets.wasm

    error: wasm32 Lean certify gate failed (0/11 sites Lean-certified)
    octets.octets (function 0), declared on K line 2: Lean cutpoint check failed. Function not proved. See loops on K lines 7, 9, 11, 16.

```k
@export_abi
pub fn octets(host: Slice[u8]) -> i64:
	facets fuel
	var parts: FixedArray[u32, 4]=fixed_new()
	var count: u32=0
	var at: u32=0
	while at<host.len:
		let begin=at
		while at<host.len and host[at]!=46: at+=1
		var v: u64=0
		for k in begin..<at:
			v=v*10+as_u64(host[k])-48
		if at<host.len:
			at+=1
		else:
			for k in count..<4:
				let shift: u32=(3-k)*8
				parts[k]=as_u32((v>>shift)&255)
	return as_i64(parts[0])
```

The reduced function isolates the compiler behavior. It omits the digit
and overflow guards of the actual reader. It has no role in publication.

I wrote temporary immutable tables of exclusive end offsets for every
sorted map. A single WebSpan index can represent a field, but the Rust
ABI cannot pass the original BTreeMap to a slice parameter. I wanted
a borrowed ordered table with checked iteration. K now validates and
merges name indices, and the adapter packs and rehydrates the tables.

I wrote a stack of WebModulesFrame values and a cursor over compact JSON
for recursive TypeKind projection. I wanted a checked depth-bounded
recursive function with a borrowed output cursor. Explicit state works,
but the stack and repeated scans remain unprofiled.

Replaying a typed JSON diagnostic originally copied its quoted value back
from an output slice into the scratch stack. On 335a4d45 the native build
reported “Lean certify gate failed on webmodules (922 residual site(s))”
and named web_world_bridge_diagnostic, function 23. Writing the decoded
string once into the diagnostic resolved the cutpoint. I wanted the
error to point directly to the failed loop invariant. This issue and the
octet repro no longer block either release build.

Cargo alternated between two private workspace roots in a single artifact
directory. Linking the generator during the second build lost the first
build's exact_static_web dependency, producing E0463. The check now links
and runs the generated probes before starting the stock dependent. Every
library path comes from Cargo compiler-artifact JSON. A second build
must not replace that graph until both probes have finished.

### A zeroed scratch slice of a computed length (3214567e)

preview.lsrk needs two scratch slices sized from the input length for
`gr_origin_of`. The K I wrote pushes zeros one byte at a time:

```k
var host: Arena[u8]=arena_new(0)
var scratch: Arena[u8]=arena_new(0)
for k in 0..<as_u32(room):
	if not host.push(0) or not scratch.push(0): return -1
let v=gr_origin_of(s: url, edit dst: host.as_mut_slice(), edit scratch: scratch.as_mut_slice())
```

The K I wished for allocates the length in one checked step and reports
the failure as a value:

```k
var host: Arena[u8]=arena_zeroed(room) else: return -1
```

### Two crates that both name a file types.lsrk (3214567e)

Vendoring nine unchanged grants files beside base 007 and web's types
failed in the lead's join: it keys vendored modules by basename, so
grants' types.lsrk and text.lsrk collide with web's types.lsrk and
base's text.lsrk. The group now commits the nine files joined into one
module, and stage.py checks that join against examples/exact3/grants. An
import that names a crate (`from "grants/text.lsrk"`) with the path kept
in the module identity would let the files stay as published.

## Remaining source and test boundaries

The table measures the inclusive Rust spans affected by the named dependency
at fa6a2bcc, divided by all assigned lines of that file. These are estimates
of affected code, including decisions already made in K inside a partly
ported function. They are neither missing-line counts nor coverage credits.
No new compiler defect is claimed. The remaining boundaries require
upstream capabilities, platform work or behavioral fixes.

| File in web | Boundary and affected spans | Share | Reproduction under repro/ |
|---|---|---:|---|
| src/modules.rs | Contract provider resolution from admitted source maps. Initialization and lookup at 59–267, 354–399, 460–493 and 552–572 still need upstream facts. | 310/746, 41.6% | modules.lsrk supplies both possible provider flags at the same loader. |
| src/modules/local.rs | A closed JavaScript provider from schema, esbuild and Oxc. Process setup and schema API at 7–52, 87–157, resource and handler calls at 158–179 and 220–239 depend on other owners. | 159/239, 66.5% | local.lsrk varies the import record for one export set. |
| src/preview.rs | Plan literal lookup through routes::split::literal_value (value, 40–47), the serde_json access to web_previews in declared_origins (55–64), and admit's walk of view nodes, handler kinds and diagnostic envelopes with source ranges (132–188). URL parsing, UTS 46 and the origin are K through the vendored grants port. | 75/210, 35.7% | The 13 origin probes and both generated URL streams match. |
| src/world.rs | Publication from the selected route and expression facts. The Rust plan still supplies the projection and receives the census at 57–105, 139–155, 179–183, 221–266 and 365–390. | 143/530, 27.0% | world.lsrk shows one site under two region selections. |
| src/world_bundle.rs | Resolving plan literals and confined file handles into a delivery. Site and option projection at 22–87 and directory reads at 94–103 and 117–137 need the owning plan and filesystem. | 97/223, 43.5% | world_bundle.lsrk exercises the literal tag and distinct error locations. |
| tests/pinned_modules.rs | Contract target validation rejects the unsupported local-auth declaration before any loader. Lines 35–57. | 23/71, 32.4% | pinned_modules.lsrk demonstrates why the loader alone cannot perform that check. |
| tests/products.rs | End-to-end product rendering and the original engine. Lines 13–42, 43–65 and 133–176 include direct engine steps and the document budget. | 97/358, 27.1% | products.lsrk consumes the observed stock Brotli count and the unmodified ceiling through oracle/repro.py. |
| tests/support/app_imports.rs | The application TypeScript owner rejects forbidden globals, missing exports and escapes before module publication, lines 69–96. | 28/96, 29.2% | app_imports.lsrk shows that a downstream byte writer cannot substitute for the resolver. |

The modules adapter still uses Rust to read viewCommand from substitute
JSON and to serialize configs and views. The local provider adapter still
serializes schema field declarations and grant types. The delivery adapter
uses the plan's literal extractor and Rust number formatting. The K DFS
takes normalized UTF-8 file names and does not establish byte ordering for
all non-Unicode OS file names. None of these boundaries is marked complete.

Run python3 -B oracle/repro.py in the group with RUST_TREE set to the
pinned checkout. The script joins the reductions with the same staged K
and records actual failing assertions. The first three source probes
for missing inputs (provider choice, JS import count and route selection)
demonstrate why the supplied host facts matter. They pass when K correctly
distinguishes the two possible inputs. They cannot produce the facts.
The import, target and products probes illustrate why the upstream Rust
cases remain partial. Only the unmodified Rust suites count at rung 3.

The local test file has both cases forwarded. The message file owns
projection and literal parsing. Rung 3 is blocked across the group by
the full web and routes suites. Stock Rust also fails both products
Brotli tests at 300 against 294 and five dependent tests. The browser
runner expects node_modules/playwright-core, absent from the pinned
checkout. No installs, threshold changes or test edits were made.

## Full-suite discrepancy on 335a4d45

The linked mechanism matrix refused one extra input in each of two
full web runs. The first error was TextColor on owned-delayed-state
with design-token. The second was TextColor on native-readonly with
design-mode. Both isolated Rust and linked controls passed. No source
owner or cause has been established. Keep the group below rung 3.
See REPORT.md and oracle/linked-failures.txt.
