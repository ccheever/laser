import S6.SurfaceObservation
import S6.SurfacePredicatePaths
import Validator.Showcase.LexerLeaf.Simple.Letter
import Validator.Showcase.LexerLeaf.Simple.At
import S6.SurfaceBytePaths
import S6.SurfaceEmit

/-!
[inferred] The scope-local interface of INTERFACE.md, for lane sc-s6scan.
`EntryContract` supplies the existing S3 input predicate AND the correspondence
of those inputs with the actual source Scope; it cannot assume source completion.
`FrameReady` is kept separate. Neither definition restricts IR callers.

[observed] The frozen S3 predicates are the preconditions in the following
`Validator.Showcase.FragmentV1.Lexer` contracts (Contracts.lean). `Entry fn c c`
contributes only the separately quantified `FrameReady fn c`.

| Function | Existing S3 entry predicate, apart from FrameReady |
|---|---|
| letter | letter_contract / scalarContract: Inputs c [(c@264, byte)] |
| digit | digit_contract / scalarContract: Inputs c [(c@359, byte)] |
| hex | hex_contract / scalarContract: Inputs c [(c@429, byte)] |
| space | space_contract / scalarContract: Inputs c [(c@536, byte)] |
| word | word_contract / scalarContract: Inputs c [(c@606, byte)] |
| at | at_contract: Source, Inputs i@698 (arbitrary u64 index) |
| punct | punct_contract: Inputs c@5734, next@5741 (u8) |
| threshold_digit | threshold_digit_contract: Pool, Inputs i@265 |
| declaration | declaration_contract: Source, start <= limit <= a.n, Inputs |
| vendor_end | vendor_end_contract: Source, start <= limit <= a.n, Inputs |
| trimmed_end | trimmed_end_contract: Source, begin <= finish <= a.n, Inputs |
| number_overflows | number_overflows_contract: Source, Pool, NumberSlice, Inputs |
| ident_end | ident_end_contract: Source, start <= limit <= a.n, Inputs |
| emit | emit_contract: Tokens, Bounded, TokenPrefix, Credit, kind/span/column bounds, Inputs |
| frame | frame_contract: Tokens, TemplateTail, scratch <= index < scratch+slots, TokenPrefix, Inputs |
| template_end | template_end_contract: Source, Tokens, start < limit <= a.n, limit+1 <= a.n+64, TemplateTail, room, TokenPrefix, Inputs |

The source additions are descriptor reads (including exact token layout and
writability), State's complete ordered field bundle, mutable State permission,
and absence of inherited loans on freshly bound source locals. `template_end`
also needs the token region free of inherited read reservations for its nested
inout calls. None is implied by S3's predicate over the IR alone. The pool is
an IR-only input: threshold_digit's source table has only the `i` parameter.
There is no List-valued inout among these sixteen frozen signatures; token
buffer inouts use descriptor correspondence plus whole heap/init equality.
All source caller continuations and unrelated permissions remain arbitrary.

The unit-body flow is explicitly `.normal`, with result `.unit`; value bodies
use `.returned result`. The IR stops at its pending return in both cases.
`Inside` excludes the captured caller continuation, including when it has its
own failing guard. It allows every nested callee and captures no completion or
fuel assumption. Invariant/rank/decrease failures carry the prescribed codes.

-- @ref LLP 0002.003.001#8-the-s6-pilot — freeze the arbitrary-caller joint interface before helper composition.
-/
namespace S6.Joint
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare
open Surface Pilot

abbrev EntryContract := EntryInput → Config → Scope → Prop

def bodyFlow (surface : Surface.Function) (result : Val) : Surface.Flow :=
  match surface.result with
  | none => .normal
  | some _ => .returned result

/-- Every observation is mandatory, including all inouts through the captured
entry frame. Unit source bodies prove normal flow and the empty IR return. -/
def Normal (fn : Validator.Showcase.FragmentV1.Function) (surface : Surface.Function)
    (entryContract : EntryContract) : Prop :=
  ∀ a c entry, FrameReady fn c → entryContract a c entry →
    ∃ values t result final,
      Checked lexerS3 a fn.body c .returned values t ∧
      t.frame = c.frame ∧ t.callers = c.callers ∧
      BodyPath fullLayouts fullProgram surface.body entry (bodyFlow surface result) final ∧
      (surface.result = none → result = .unit) ∧
      Surface.returnValues result = .ok values ∧
      SharedStateAgree fn c.frame t.state final.context

/-- A function's continuation is outside its body. A nested call may have more
callers; at the captured depth the original frame and unconsumed body remain. -/
def Inside (entry current : Config) : Prop :=
  entry.callers.length ≤ current.callers.length ∧
  (current.callers.length = entry.callers.length →
    current.callers = entry.callers ∧ current.frame = entry.frame ∧ current.todo ≠ entry.todo)

/-- A finite actual IR path that has not returned to the captured continuation.
This admits nested calls, arbitrary caller stacks, and partial writes. -/
def Within (fn : Validator.Showcase.FragmentV1.Function) (entry stopped : Config) : Prop :=
  ∃ count, Steps lexerS3 count {entry with todo := .stmt fn.body :: entry.todo} stopped ∧
    ∀ k current, k ≤ count →
      Steps lexerS3 k {entry with todo := .stmt fn.body :: entry.todo} current → Inside entry current

inductive FailureCode : Outcome → String → Prop where
  | guard : FailureCode (.guardFailure site code) code
  | invariant : FailureCode (.annotationFailure .invariant site) "E_INVARIANT_FAILED"
  | rank : FailureCode (.annotationFailure .rank site) "E_DECREASES_FAILED"
  | decrease : FailureCode (.annotationFailure .decrease site) "E_DECREASES_FAILED"

/-- Equal-code trap correspondence at the real failure state, retaining every
write and every inout even when the IR has stopped in a nested callee. -/
def Trap (fn : Validator.Showcase.FragmentV1.Function) (surface : Surface.Function)
    (entryContract : EntryContract) : Prop :=
  ∀ a c entry, FrameReady fn c → entryContract a c entry →
    ∀ stopped trapped outcome code,
      Within fn c stopped → step lexerS3 stopped = .halt outcome trapped →
      FailureCode outcome code →
      ∃ final, TrapPath fullLayouts fullProgram surface.body entry code final ∧
        SharedStateAgree fn c.frame trapped.state final.context

namespace Entry

/-- Full shared bytes and initialization, including unused buffer tails. -/
def heap (c : Config) (entry : Scope) : Prop :=
  c.state.mem = entry.context.heap.mem ∧
  c.state.initialized = entry.context.heap.initialized

/-- Descriptor correspondence includes layout, extent, region and permission.
S3's IR descriptor alone does not constrain the source descriptor. -/
def source (a : EntryInput) (entry : Scope) : Prop :=
  machineRead entry.context entry.loans "b" = .ok (.buffer (sourceBuffer a))

def tokens (a : EntryInput) (entry : Scope) : Prop :=
  machineRead entry.context entry.loans "toks" = .ok (.buffer (Simple.tokenBuffer a))

mutual
 def boundNames : List Surface.Stmt → List String
   | [] => []
   | stmt :: rest => boundStmtNames stmt ++ boundNames rest
 def boundStmtNames : Surface.Stmt → List String
   | .letMut n _ | .binding _ n _ _ => [n]
   | .branch _ yes no => boundNames yes ++ boundNames no
   | .elseIf _ yes no => boundNames yes ++ boundStmtNames no
   | .loop _ _ _ body | .annotatedLoop _ _ _ body => boundNames body
   | .forRange n _ _ body => n :: boundNames body
   | _ => []
end

/-- Source binding does not clear inherited loans on the introduced name.
This source-side permission fact is absent from the S3 entry predicate.
Loans of unrelated roots remain arbitrary. -/
def localsAvailable (surface : Surface.Function) (entry : Scope) : Prop :=
  ∀ name ∈ boundNames surface.body, entry.loans.contains name = false

/-- Every IR State field has the corresponding source kind, value and order. -/
def state (entry : Scope) (s : LexState) : Prop :=
  machineRead entry.context entry.loans "s" = .ok (.record (stateFields s))

/-- Arbitrary u64 index, including lookahead beyond the descriptor. -/
def «at» (a : EntryInput) (c : Config) (entry : Scope) : Prop :=
  ∃ i : BitVec 64, Source a c ∧ Inputs c [("i@698", .bits .w64 i)] ∧
    source a entry ∧
    machineRead entry.context entry.loans "i" = .ok (Val.nat .size i.toNat) ∧ heap c entry

def punct (_ : EntryInput) (c : Config) (entry : Scope) : Prop :=
  ∃ byte next : BitVec 8,
    Inputs c [("c@5734", .bits .w8 byte), ("next@5741", .bits .w8 next)] ∧
    machineRead entry.context entry.loans "c" = .ok (Val.nat .u8 byte.toNat) ∧
    machineRead entry.context entry.loans "next" = .ok (Val.nat .u8 next.toNat) ∧ heap c entry

def threshold_digit (a : EntryInput) (c : Config) (entry : Scope) : Prop :=
  ∃ i : BitVec 64, Pool a c ∧ Inputs c [("i@265", .bits .w64 i)] ∧
    machineRead entry.context entry.loans "i" = .ok (Val.nat .size i.toNat) ∧ heap c entry

/-- S3's two bounds/inputs with all three actual source parameters. -/
def slice (firstIR lastIR firstSource lastSource : String) (surface : Surface.Function)
    (a : EntryInput) (c : Config) (entry : Scope) : Prop :=
  ∃ first last : Nat, Source a c ∧ first ≤ last ∧ last ≤ a.n ∧
    Inputs c [(firstIR, u64 first), (lastIR, u64 last)] ∧
    source a entry ∧
    machineRead entry.context entry.loans firstSource = .ok (Val.nat .size first) ∧
    machineRead entry.context entry.loans lastSource = .ok (Val.nat .size last) ∧
    localsAvailable surface entry ∧ heap c entry

abbrev declaration : EntryContract := slice "start@2849" "limit@2862" "start" "limit" Pilot.declaration
abbrev vendor_end : EntryContract := slice "start@3890" "limit@3903" "start" "limit" vendorEnd
abbrev trimmed_end : EntryContract := slice "begin@4967" "finish@4980" "begin" "finish" trimmedEnd
abbrev ident_end : EntryContract := slice "start@811" "limit@824" "start" "limit" identEnd

def number_overflows (a : EntryInput) (c : Config) (entry : Scope) : Prop :=
  ∃ first last : Nat, Source a c ∧ Pool a c ∧ NumberSlice a c.state.mem first last ∧
    Inputs c [("begin@4894", u64 first), ("end@4907", u64 last)] ∧
    source a entry ∧
    machineRead entry.context entry.loans "begin" = .ok (Val.nat .size first) ∧
    machineRead entry.context entry.loans "end" = .ok (Val.nat .size last) ∧
    localsAvailable numberOverflows entry ∧ heap c entry

/-- The source token descriptor and writable State root are explicit additions
to the S3 facts. Every State field is matched by `state` and `Inputs`. -/
def emit (a : EntryInput) (c : Config) (entry : Scope) : Prop :=
  ∃ (s : LexState) (kind first last col available : Nat),
    Tokens a c ∧ s.Bounded a ∧ TokenPrefix a c s.ntok ∧ Credit a s.ntok available ∧
    kind ≤ 41 ∧ first ≤ last ∧ last ≤ a.n ∧
    1 ≤ col ∧ col + (last-first) ≤ a.n+1 ∧ (s.nref = 0 → 1 ≤ available) ∧
    Inputs c ([("kind@937", u32 kind), ("begin@948", u64 first),
      ("end@961", u64 last), ("col@972", u64 col)] ++ s.values "s@989") ∧
    tokens a entry ∧ state entry s ∧
    machineRead entry.context entry.loans "kind" = .ok (Val.nat .u32 kind) ∧
    machineRead entry.context entry.loans "begin" = .ok (Val.nat .size first) ∧
    machineRead entry.context entry.loans "end" = .ok (Val.nat .size last) ∧
    machineRead entry.context entry.loans "col" = .ok (Val.nat .size col) ∧
    entry.readonly.contains "s" = false ∧ heap c entry

def frame (a : EntryInput) (c : Config) (entry : Scope) : Prop :=
  ∃ (committed scratch slots index : Nat) (depth : BitVec 32),
    Tokens a c ∧ TemplateTail a committed scratch slots ∧ scratch ≤ index ∧ index < scratch+slots ∧
    TokenPrefix a c committed ∧
    Inputs c [("at@1288", u64 index), ("depth@1298", .bits .w32 depth)] ∧
    tokens a entry ∧
    machineRead entry.context entry.loans "at" = .ok (Val.nat .size index) ∧
    machineRead entry.context entry.loans "depth" = .ok (.scalar .u32 (.bits .w32 depth)) ∧ heap c entry

/-- Nested mutable frame calls need the token region free of inherited read
reservations, a source permission fact absent from S3. Other regions and all
unrelated loans/readonly names are left arbitrary. -/
def template_end (a : EntryInput) (c : Config) (entry : Scope) : Prop :=
  ∃ start limit committed scratch slots : Nat,
    Source a c ∧ Tokens a c ∧ start < limit ∧ limit ≤ a.n ∧ limit+1 ≤ a.n+64 ∧
    TemplateTail a committed scratch slots ∧ limit-start ≤ slots ∧ TokenPrefix a c committed ∧
    Inputs c [("start@1450", u64 start), ("limit@1463", u64 limit), ("scratch@1476", u64 scratch)] ∧
    source a entry ∧ tokens a entry ∧
    machineRead entry.context entry.loans "start" = .ok (Val.nat .size start) ∧
    machineRead entry.context entry.loans "limit" = .ok (Val.nat .size limit) ∧
    machineRead entry.context entry.loans "scratch" = .ok (Val.nat .size scratch) ∧
    entry.context.reservations.any (fun r => r.1 == "toks") = false ∧
    localsAvailable templateEnd entry ∧ heap c entry

/-- The scalarContract input, with its corresponding source read and whole
shared heap. Permissions are the Scope's actual lists, without a shortcut. -/
def scalar (irName : Name) (_ : EntryInput) (c : Config) (entry : Scope) : Prop :=
  ∃ byte : BitVec 8,
    Inputs c [(irName,.bits .w8 byte)] ∧
    machineRead entry.context entry.loans "c" = .ok (Val.nat .u8 byte.toNat) ∧
    c.state.mem = entry.context.heap.mem ∧
    c.state.initialized = entry.context.heap.initialized

abbrev letter : EntryContract := scalar "c@264"
abbrev digit : EntryContract := scalar "c@359"
abbrev hex : EntryContract := scalar "c@429"
abbrev space : EntryContract := scalar "c@536"
abbrev word : EntryContract := scalar "c@606"

end Entry

end S6.Joint

namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare Surface

/-- M0 smoke proof: the full joint, at any actual source Scope and IR caller. -/
theorem letter_normal : Joint.Normal LaserFragment.fn_939 letter Joint.Entry.letter := by
  intro a c entry ready contract
  obtain ⟨byte,inputs,read,mem,initialized⟩ := contract
  obtain ⟨exit_,values,t,count,segment,post,safe,immutable⟩ :=
    Simple.letter a c byte LaserFragment.fn_939 rfl c ⟨ready.1,⟨rfl,ready⟩,inputs⟩
  cases exit_ <;> simp only [Posts.at,returns] at post
  obtain ⟨rfl,effect,_⟩ := post
  refine ⟨[.bool (letterByte byte.toNat)],t,.bool (letterByte byte.toNat),entry,
    ⟨count,segment,safe,immutable⟩,effect.1,effect.2.1,
    BodyPath.result (letter_expression_path byte.isLt read),?_,rfl,?_,?_,?_⟩
  · simp [letter]
  · exact (funext fun addr => (effect.2.2.2.2.1 addr (by simp)).1).trans mem
  · exact (funext fun addr => (effect.2.2.2.2.1 addr (by simp)).2).trans initialized
  · simp [InoutsAgree,LaserFragment.fn_939]

#print axioms letter_normal

theorem context_read_of_machine_read
    (read : machineRead ctx loans name = .ok value) : ctx.read name = .ok value := by
  unfold machineRead at read
  split at read
  · cases read
  · exact read

/-- The extra layouts cannot alter an access through the exact u8 descriptor. -/
theorem full_source_read_field (a : EntryInput) (ctx : Surface.Context) (index : Nat)
    (buf : ctx.buffer "b" = .ok (sourceBuffer a)) (hi : index < a.n+64)
    (nowrap : a.source.toNat+(a.n+64) ≤ 2^64)
    (initialized : ctx.heap.initialized (a.source+BitVec.ofNat 64 index) = true) :
    readField fullLayouts ctx "b" index "value" =
      .ok (Val.nat .u8 (byteAt a ctx.heap.mem index)) := by
  have env : address fullLayouts ctx "b" index "value" false =
      address layouts ctx "b" index "value" false := by
    simp only [address,buf]
    rfl
  simpa only [readField,env,Val.nat,byteAt,IntTy.width,Width.bits,
    BitVec.ofNat_toNat,BitVec.setWidth_eq] using
    source_read_field a ctx index buf hi nowrap initialized

/-- The second smoke test covers a descriptor, a heap read, and both branches,
including every u64 out-of-range index, under the full source environment. -/
theorem at_normal : Joint.Normal LaserFragment.fn_944 atFn Joint.Entry.at := by
  intro a c entry ready contract
  obtain ⟨i,source,inputs,bufRead,indexRead,mem,initialized⟩ := contract
  obtain ⟨exit_,values,t,count,segment,post,safe,immutable⟩ :=
    Simple.at a c i LaserFragment.fn_944 rfl c ⟨ready.1,⟨rfl,ready⟩,source,inputs⟩
  cases exit_ <;> simp only [Posts.at,returns] at post
  obtain ⟨rfl,effect⟩ := post
  let n := if i.toNat < a.n+64 then byteAt a c.state.mem i.toNat else 0
  have buf : entry.context.buffer "b" = .ok (sourceBuffer a) := by
    simp [Surface.Context.buffer,context_read_of_machine_read bufRead,
      Bind.bind,Except.bind,Pure.pure,Except.pure]
  have hn : a.n ≤ 16777214 := source.1.1.1
  have body : BodyPath fullLayouts fullProgram atFn.body entry
      (.returned (Val.nat .u8 n)) entry := by
    have test : ExprPath fullLayouts fullProgram (.binary .lt (.var "i") (.len "b")) entry
        (.bool (i.toNat < a.n+64)) entry := by
      apply ExprPath.nat_binary (ExprPath.var indexRead)
        (ExprPath.len bufRead (by change a.n+64 ≤ 9007199254740991; omega)) rfl rfl
        i.isLt (by change a.n+64 < 2^64; omega)
      rfl
    apply BodyPath.branch test
    by_cases hi : i.toNat < a.n+64
    · simp only [hi,decide_true,↓reduceIte,List.append_nil]
      apply BodyPath.result
      apply ExprPath.byteIndex (ExprPath.var indexRead) (nat_value .size i.toNat i.isLt)
      simpa only [n,hi,ite_true,mem] using
        full_source_read_field a entry.context i.toNat buf hi (Simple.source_nowrap source)
          (by rw [← initialized]; exact Simple.source_initialized source i.toNat hi)
    · simp only [hi,decide_false,Bool.false_eq_true,↓reduceIte,List.append_nil]
      change BodyPath fullLayouts fullProgram [.result (.num .u8 0)] entry
        (.returned (Val.nat .u8 n)) entry
      simpa only [n,hi,ite_false] using
        (BodyPath.result (layouts := fullLayouts) (p := fullProgram) (s := entry)
          (ExprPath.num (k := .u8) (n := 0) (by decide)))
  refine ⟨[u8 n],t,Val.nat .u8 n,entry,⟨count,segment,safe,immutable⟩,
    effect.1,effect.2.1,body,?_,rfl,?_,?_,?_⟩
  · simp [atFn]
  · exact (funext fun addr => (effect.2.2.2.2.1 addr (by simp)).1).trans mem
  · exact (funext fun addr => (effect.2.2.2.2.1 addr (by simp)).2).trans initialized
  · simp [InoutsAgree,LaserFragment.fn_944]

#print axioms context_read_of_machine_read
#print axioms full_source_read_field
#print axioms at_normal
end S6.Pilot
