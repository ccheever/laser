# Contract sites and development selections

This group owns the site map and selection operations in the parent
[plan](../PLAN.md). Join the frozen declarations and foundation once,
then regions, sites, choices and arms in that order. Run `./check.sh`
with the environment in PORTING.md, or `./check.sh bench` for the
paired region check. Use u32 indices in one checked generation. A missing
reference is CL_NONE. The input generation owns the syntax, plan and
interned references until return. No native pointer is retained.

| Rust interface | K counterpart | Owner |
|---|---|---|
| CaptureSites, None, Mapped, WithOmissions, Admission, Verification, Selection, Publication { omissions } | ClCaptureSites tags 0 through 6 and payload | Entry supplies the mode |
| CaptureSites::from, is_mapped | cl_capture_sites_from, cl_capture_sites_is_mapped | Pure mode conversion |
| Sites, captures_callers | ClSites, cl_sites_captures_callers | The job owns the active map, then the result owns it |
| BindingSpans, props, events | ClBindingSpans, cl_sites_literal_request, cl_sites_record_bindings | Sites owns the last span at each key |
| Declared, name, span, instance, component | ClDeclared, cl_sites_declared | Sites owns slots, derives, resources, actions, timers, sequences, tool names |
| NodeSite, span, end, instance, component_def, parent, slot_hosts, rows, omitted, looks, button, part, library | ClNodeSite, cl_sites_record, cl_sites_style_rows | Sites appends in node order, elements supplies the enclosing context and omissions |
| ButtonSite, native, bare_reason, migrate | ClButtonSite | Controls supplies the decision, the node retains it |
| Written, span, name | ClWritten | Origin retains the authored attribute |
| Origin, Own, Class, Tag, State, Folded, label, written | ClOrigin tags 0 through 4, cl_origin_label, cl_origin_written | Site rows own origin trees and strings |
| Sites instances, component_uses, regions, region_spans, extents | cl_sites_parent_fits, cl_sites_shared_body, cl_sites_region, cl_sites_check_regions | Sites rebases instances and owns both region lists. Entry checks both before publication |
| Sites surface_signatures, nodes, binding_spans, translations, commands, writes | ClSites, cl_sites_capture | Sites owns enabled tables. Their producers append during lowering |
| Input, Choice, unwritten, row, choose, Pending | ClSelectionInput, ClChoice, cl_selection_unwritten, cl_selection_row, cl_selection_choose, ClPending | Choice owns candidates, expression and ordered conditions. Elements queues the lexical context |
| Selection, key, candidates, winner, guards, inputs, Sites selections and selection_program | ClSelection, cl_selection_program | Drain pending once. Compile under each declaration, then publish only after builder finish |
| Authored, new, record, AttributeArms, key, attribute, winner, leaves, condition, Sites attribute_arms and arm_program | ClAuthored, cl_selection_record, ClAttributeArms | The job owns a lazy span index. Sites retains accepted records and relative bytecode |

Expression compilation, state composition, syntax traversal and plan
construction belong to their respective producers. The Rust adapter
supplies those calls for isolated integration. Synchronous callers
lend disjoint storage. Discard unpublished output on refusal or trap.
There is no asynchronous work or work credit in these two modules.

## Measurement rule

Compare optimized region count checks, alternating equal counts with
owner-only and span-only failures. Include the diagnostic bytes in the
result check. Report paired elapsed times and process peak RSS without
a replacement claim.

## Running the checks

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and
RUST_TREE as in [PORTING.md](../../../PORTING.md). Use the pinned
toolchain. The check reads EXACT3_PIN and K_PIN from the environment,
falling back to exact3-pin and compiler-pin under KPORT. It needs Cargo's offline
cache, kmutate on PATH, Python 3 and Node. All generated libraries,
test modules, copies of the Rust tree and logs go under
`$CARGO_TARGET_DIR/sites`. Use a separate target directory for an
unrelated Cargo run. The check compares all K files under the lead's
vendor/base with the latest numbered base snapshot, including nested
files. It prints each match and refuses a different file before building.

* `./check.sh` harvests the private fixtures in a scratch copy, compares
  each vector with [the pinned answers](oracle/vectors.txt), runs K
  parity, Lean, native, fault and Wasm checks, runs kmutate on each
  production source, builds the hosted adapter, runs both Cargo suites
  and writes `$CARGO_TARGET_DIR/sites/evidence.json`. Compare it with
  [the committed result](evidence.json). Only the lead's disposable
  staging copy needs a newly created local evidence file. The check
  leaves any existing copy unchanged.
* For separate runs, `./check.sh core` performs the same steps apart
  from kmutate. `./check.sh mutations` performs the kmutate pass.
  The targeted faults in [faults.py](oracle/faults.py) run in core too.
  After `./check.sh join`, use `python3 -B oracle/mutate.py --extra`
  for a second sample of twelve edits per file with seed 2026.
* `./check.sh join` stages the production and test modules.
  `./check.sh replay` uses the committed vectors without a Rust tree.
  `./check.sh harvest` saves a fresh vector file in scratch for review.
  `./check.sh bench` prints the region baseline and peak RSS.

## Storage at the adapter

The synchronous ABI uses the disjoint slice option in the parent plan.
K assigns row ordinals, computes bounds and advances the declaration
cursor. K fills lists of instance triples, paired style indices and
binding updates. It chooses the contents of the region and node records.
A returned length commits a prefix. A refused length invalidates the
scratch output. The selection index has caller-lent slots and K owns
hashing, probing, duplicate replacement, counting and lookup. Nothing
points into scratch across a return. The active job retains its backing
storage until ownership passes to the result or the job is dropped.

For binding spans K uses a private, call-local index. Each high byte of
a u16 key selects a page allocated on first use in an Arena of u32
output offsets. The low byte selects the slot. Props precede events,
so an event can replace a prop's index entry without overwriting its
output. Repeated writes within a kind update the original row. No
scratch address is stored in the published map. The largest possible
index has 256 pages of 256 words, plus the 256-word directory.

A supplied instance parent is an offset. K checks addition to the base
independently of how many rows arrive. The adapter retains the original
presence bit so a sum of u32::MAX is distinct from absence. A present
input with the sentinel value goes through cl_sites_parent_fits before
projection. The adapter checks for a refused prefix before slicing.

The hosted adapter replaces the method bodies in a second disposable
copy. It retains Rust's public field types because other groups read and
mutate those fields directly. It lends buffers, translates syntax and
Plan rows, materializes Vec, Box, OnceCell and map results, and calls the
unported producers. Tree projection walks ternary, match and let result
children, preserving the lexical payload for reconstruction. K selects
the output operation for each row, validates the postorder shape,
rebases the right branch and builds each Boolean guard. The Rust host
executes declaration, builder and expression requests in K's order.
The other Rust modules still supply the syntax walk and names, state
fold, type and style queries, anatomy rows, event spelling, literal
classification, lexical scope, expression assembler and Plan builder.
The joined group consumes these producers' projected rows or responses.
No generated binding or Rust fixture is needed to build the K library.

The four production sources contain 630 lines. Scaffolding counts from
`wc -l` are 2,289 lines of oracle code outside adapter, including
498 K replay lines, and 1,198 lines in adapter, including its Python
installer and wrapper. These exclude vectors, reports, the shell entry
point and compiler-generated bindings. None count toward the port.

## Audit checks

The reference test crate links the same native K library as the adapter.
[generated.rs](oracle/generated.rs) uses seed 1243 for one million
origin and declaration projections plus one million authored-arm
programs. The generator calls the original Rust methods, compares K
buffers and reports the case ordinal and input at the first mismatch.
It also checks which one-byte strings Rust admits as UTF-8. Invalid
strings are checked at the K byte boundary before a Rust String exists.
Text handling uses no versioned Unicode property tables. The only float
arithmetic is addition and equality on finite candidate ordinals. Plan
number payloads are wire data. They are compared as bits, including
signed zero. There are no generated NaN arithmetic results or platform
math calls.

The [probe](oracle/adapter/probe.py) instruments a scratch copy of the
compiler's generated forwarding bindings. Successful returns record
the exported name once. The normal adapted harvest must match the
reference's vectors plus the compiled winner, guards and input bodies.
For each exported operation the probe runs the same executable again
with that operation short-circuited to its type's default value. Both a
missing call and a wrong result fail the normal gate. The bypass gate
also requires an output difference or a failed harvest for every edit.
The environment probes only observe the tests. No production K path
depends on them.

The K region checker takes three u64 totals for the two 64-bit hosts.
It returns the exact Rust diagnostic even above the u32 range. Job
references remain u32 and the ABI checks lengths before conversion.
The host checks projection indices before handing them to the ABI.
A projection that exceeds the job representation cannot be passed to
the group. This limit is separate from the model's count diagnostic.

Plan access is conditional. The literal request checks the binding kind
and capture policy first, then checks the offset and length against both
the wire width and the backing store. Selection receives the full Plan
byte store. K checks the range only after syntax, conflict and gap tests
have admitted the row. The adapter translates an invalid range refusal
back into a panic with the Plan accessor. The reference harness catches
panics for the same malformed inputs. Refusal and ordinary omission are
distinct expected outcomes in the K vectors.

The full and core checks run [the binding size test](oracle/scale.rs)
against the optimized library. The test verifies every distinct row at
2,048 and 32,768 keys and compares median CPU time per row using the
POSIX process clock. The larger case may cost up to 2.5 times as much
per row to allow for memory hierarchy and timing noise. Results appear
under rung2.binding_scale in the evidence. See [the audit response](AUDIT-RESPONSE.md)
for the observed regression and its fix.
