# FragmentV1 producer interface

[inferred] Lane A's S2 interface, 2026-10-24. Import
`Validator.Showcase.FragmentV1`; namespace `Validator.Showcase.FragmentV1`.
This file describes the compiled schema. Interpreter/proofs are implemented
in `FragmentV1Eval`, `FragmentV1Exec`, `FragmentV1Check`,
`FragmentV1Relation`, `FragmentV1Lemmas`.
S1 is unchanged. [observed] Governing design: `showcase/FRAGMENT.md` §§2–3.

## Canonical terms

`Program` fields: `provenance`, `layouts`, `constants`, `functions`, `entry`.
`Provenance`: `format` (default `fragment-v1`), `sourceRevision`,
`semanticsHash`, `relationHash`, `primitiveIdentities`, `elaborations`.
Hashes record provenance; they are not proofs.

`Function`: `name`, `declarationId`, `locals : List Local`, `params`,
`results : List Ty`, `body : Stmt`. Every local, including parameters and
fresh temporaries, is declared once. `Local = {name, ty, root}`: scalarized
record fields share the checked source binding's `root`; unrelated locals
have distinct roots. Unit returns `[]`; records/tuples return scalar lists.
An Option uses a bool tag plus payload locals and an explicit unwrap guard.

`Ty.bool`, `.int Width Signedness SourceKind`, `.lane128`.
Widths: `.w8/.w16/.w32/.w64`; signs: `.unsigned/.signed`;
source metadata `.machine` (default), `.size` (u64), `.i53` (signed 64).
Invalid source kind/width combinations are malformed.
`Value.bool b`, `.bits width bitvec`, `.lane128 bitvec128`.
Machine arithmetic wraps at its explicit width. Source overflow checks and
size/i53 wrapping adjustment must be printed; metadata is not an implicit
arithmetic transformation. `ctz/clz` use a sign/zero-extended 64-bit operand,
return u32, and return 64 for zero, including narrow kinds.

`Expr.local name`, `.lit value`, `.len buffer`,
`.unary UnOp sign arg`, `.binary BinOp sign lhs rhs`,
`.andThen lhs rhs`, `.orElse lhs rhs`, `.boolNot arg`,
`.cast width sign arg`, `.inRange sign arg lo hi`,
`.safe BinOp sign lhs rhs lo hi`, `.lane LaneOp args`.
`inRange` and `safe` use exact mathematical integer bounds; `safe` includes
nonzero divisor and a machine-width shift count. Print source shift bounds
separately (size <53, i53 <54). Cast sign is the input extension mode;
the destination local retains its target sign. Print source conversion checks. `Expr` has no loads or calls.
BinOps: add/sub/mul/div/rem/and/or/xor/shl/shr/eq/ne/lt/le/gt/ge.
UnOps: neg/not/ctz/clz. `andThen/orElse` short circuit.
LaneOps: splat/eq/gt/ge/and/or/bic/not/tbl/shrn4,
`extract (Fin 16)`, `shr (Fin 8)`, `ext (Fin 16)`; reuse S1 byte order.
fromHalves takes [lo:u64,hi:u64]; low64/high64 unpack a lane into u64.

## Statements and checks

`Stmt.skip`, `.assign dst expr`, `.seq first second`,
`.guard condition site code`, `.fact Fact`,
`.load dst buffer index field Check`, `.store buffer index field value Check`,
`.checkAccess buffer index fields write Check` (checks without accessing),
`.loadLane dst buffer byteOffset Check`, `.storeLane buffer byteOffset value Check`,
`.ite prep condition yes no`, `.while prep condition LoopAnn body`,
`.call dsts function args site`, `.ret exprs`, `.breakLoop`, `.continueLoop`.
`block : List Stmt → Stmt` is just a visible sequence abbreviation; unfold it
in the authoritative constructor view. Ordered matches become ordered nested
`ite` with a saved scrutinee. For ranges, save endpoints once, then use while;
continue must run the printed range increment before re-testing.

Condition preparation executes on every test. For effectful short-circuit
operands, print nested `ite` blocks so skipped operands are never prepared.
Only letter/digit/word/space/hex expand: first print eager argument assignments
left to right to fresh temporaries, then the complete comparisons/branches.
No opaque semantic callback or hidden host lexer is admitted.

`Site = {file, line, column, inlineFrames}`; inline frames outermost first.
`Fact = {name, proposition : Expr, origin, site}`;
`Origin.source/.entry/.invariant loopName`.
`Check.guard site code` or `.fact name origin site` attaches to the exact
buffer/index/field access proposition. Facts are checked obligations, never
assumed because their origin says invariant. False facts are annotation
failures; false guards retain their site/code.

`LoopAnn = {name, invariants : List Clause, rank : Expr, site}`;
`Clause = {proposition, site}`. Check invariants at the header and back edge;
rank uses typed-local/operation signedness and must be nonnegative and strictly decrease across normal/continue back
edges. Break exits the nearest loop; return exits the current function.
Annotations are evaluator diagnostics, not source traps or S3 proofs.

## Calls and buffers

`Param.value localName` ↔ `CallArg.value expr`.
`Param.inout localNames` ↔ `CallArg.inout callerLocalNames`: ordered scalar
fields of one complete source root (singleton for scalars). Bind the same
caller cells; no copy-in/out. `.value` snapshots once in source order.
`Param.buffer {name,layout,writable}` ↔ `CallArg.buffer callerBufferName`:
forward an immutable descriptor; read-only borrowing may restrict permission.
No descriptors in scalar locals, returned values, or memory records.

Reject repeated mutable roots, distinct mutable fields of one root, shared
borrows overlapping mutable roots, and a later argument reading an already
reserved mutable root. An earlier scalar snapshot is allowed. Buffer region
identity survives forwarding. Check source reservations before hoisting argument
preparation: fresh temporaries must not erase a later reserved-root read.
Call graph is acyclic; recursion is malformed.

`Layout = {name,stride,alignment,fields : List Field}`;
`Field = {name,offset,ty}`. Explicit little-endian accesses use natural-number
address arithmetic checked before converting to Addr, so no effective-address
wrap. Bool fields occupy one byte. A lane field occupies 16 bytes. loadLane/storeLane check a whole 16-byte range
at a byte offset into the descriptor; failed checks perform no partial access.
`Buffer = {name,region,role,base,length,layout,writable}`: length in elements;
roles source/tokens/refusals/levels/saved/frames/constant. Initial read bytes
must be marked initialized; stores initialize only their actual field bytes.
Print checkAccess before preparing indexed-record RHS fields, then ordered stores.
Padding in records remains hidden. `Constant = {name,bytes,alignment}`;
constant borrows are read-only, matched to pool bytes by EntryContract;
constant descriptors are forwarded to every callee.
Threshold pool: numeric digits 0..9, default 0, explicit +48; no generic table
conversion. Every performed data access is recorded with region, role,
read/write, address, byte width and site. Safety is separate from observation.

## Entry, execution and observation

`EntryBinding`: function/source/logicalLength/tokens/tokenCapacity/refusals/
levels/saved/frameArea names, `frameBytes`, `frameAlignment` (default 8),
maxInput=16777214, paddingBytes=64, paddingByte=10, levelCount=5793,
levelStride=16. `frameBytes` is an explicit S3 parameter, not stack allocation.
Bind source length exactly n+64, two disjoint 5793-element Level partitions
(stride 16, indent u64 offset 0, bool offset 8), tokens stride 16/alignment 4,
refusals stride 12/alignment 4; all regions nonwrapping and disjoint, except
a declared read-only constant pool may be a view wholly inside the image.
EntryShape fixes the seven source parameters and three size results; frames
are private. The complete entry contract requires valid UTF-8, LF padding, capacities
2*n+1 and 20, immutable input/constants, and mapped uninitialized scratch.

The evaluator uses an explicit continuation stack. `run program fuel config`
is total and charges one unit per small transition, including calls and loop
checks. Budget zero is exhaustion; completed outcomes remain completed at
larger budgets. Finite budgets do not prove universal termination.
Outcomes: `.normal`, `.returned values`, `.guardFailure site code`,
`.annotationFailure kind site`, `.exhausted`, `.malformed message`.
Loop exits are internal control states, not successful top-level outcomes.
Bad types/names/modes, illegal loop exits, recursion, aliases and invalid
layouts are malformed. Failed explicit access checks follow their Check tag.
startChecked validates all branches, modes, aliases and the acyclic call graph;
start is the unchecked generic test entry. Import FragmentV1Check for startChecked;
its inputs are List (Name × Value), buffers List Buffer, memory Mem,
initialization Addr → Bool; it returns Except String Config.
run returns Result {outcome, config}; config.state contains mem and accesses.
entryStart (FragmentV1Relation) constructs the lexer state from EntryInput
(source/tokens/refusals/scratch/frames addresses, n/tokenCapacity, pools and
imageBase/imageBytes). EntryContract is a Prop; entryStart does not decide it.
observeResult input result returns Option Observation (Nat counts and visible prefix).
The result retains memory and the inspectable access log (newest first).

Observation: ntok/nref/consumed always agree. If nref=0 compare only token
prefix [0,ntok); otherwise compare only refusal prefix [0,nref), in order.
Hide token data on refusal, output tails, scratch/spills, locals/registers.
Do not compare access traces or budgets. Access safety, input/constants
preservation, fetched-PC/return/SP/x30 conditions are separate obligations.
Machine and IR budgets may differ. This defines an S3 interface, not S3 proof.

## Worked example

[observed] `FragmentV1Example.lean` quotes scan.lsr's real `at` function and
its exact constructor term, including declaration identity, typed locals,
read-only buffer parameter, source site and checked branch access fact.
It is imported separately so producer terms need only the schema.

## Interface change log (UTC)

- 2026-10-24T23:09:41Z: initial compiled schema and worked example term published;
  interpreter and proof implementation continues without schema redesign.
- 2026-10-24T23:13:44Z: correction: added checkAccess to validate an indexed
  record target before effectful RHS preparation, preserving source order.
- 2026-10-24T23:22:21Z: corrected the access-check milestone timestamp; documented
  implemented entry APIs, typed rank signs, global pool forwarding and log order.
- 2026-10-24T23:25:42Z: correction: added Lane128 pack/unpack and whole-range lane
  accesses so scalarized lo/hi records and byte buffers support exact bridges.
- 2026-10-24T23:30:21Z: correction: documented source-kind width constraints and
  completed entry/result API types; EntryContract remains a proof obligation.
- 2026-10-24T23:37:00Z: correction: clarified source shift limits, cast extension sign,
  reservation checks before argument hoisting, and exact EntryShape adaptation.
- 2026-10-24T23:46:41Z: correction: allow read-only pool views inside the image;
  EntryContract checks unique placements and the selected descriptor’s exact bytes.
- 2026-10-24T23:54:34Z: integration correction: static call argument checking
  starts with constant descriptors only, accumulating parameter borrows once.
  Repeated parameter names and mutable/shared aliases remain rejected.
  The original 112 semantic cases and five integration regressions pass (117/117).
