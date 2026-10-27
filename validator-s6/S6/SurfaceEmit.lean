import S6.SurfaceIdent
import Validator.Showcase.LexerLeaf.Simple.Emit

-- @ref LLP 0002.003#4-sequence-gates-and-cost — S6 source records and ordered token stores.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Surface
open Validator.Showcase.FragmentV1.Lexer
open Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

def stateFields (s : LexState) : List (String × Val) := [
  ("ntok",Val.nat .size s.ntok),("nref",Val.nat .size s.nref),
  ("depth",Val.nat .size s.depth),("line",Val.nat .u32 s.line),
  ("base",Val.nat .size s.base),("seen",Val.nat .size s.seen),
  ("first",Val.nat .u32 s.first),("second",Val.nat .u32 s.second)]

def scalarType : Val → Option STy
  | .scalar k _ => some (.int k)
  | .bool _ => some .bool
  | _ => none

/-- The independently printed State declaration checks the source bundle's
field names and integer kinds, not just the name `State` in emit's signature. -/
theorem state_schema (s : LexState) :
    (stateFields s).map (fun (name,value) => (name,scalarType value)) =
      stateDecl.fields.map (fun (name,type) => (name,some type)) := rfl

def scalarIRType : STy → Option Ty
  | .int .u8 => some (.int .w8 .unsigned)
  | .int .u32 => some (.int .w32 .unsigned)
  | .int .size => some (.int .w64 .unsigned .size)
  | .int .i53 => some (.int .w64 .signed .i53)
  | .bool => some .bool
  | _ => none

theorem token_schema : tokenLayout.fields.map (fun field => (field.name,some field.ty)) =
    tokenDecl.fields.map (fun (name,type) => (name,scalarIRType type)) := rfl

def emitContext (a : EntryInput) (heap : State) (s : LexState) (kind begin finish col : Nat) : Surface.Context :=
  ⟨[("s",.record (stateFields s)),("kind",Val.nat .u32 kind),
    ("begin",Val.nat .size begin),("end",Val.nat .size finish),("col",Val.nat .size col)],
    [tokenBuffer a],heapView heap,[]⟩

/-- Ordered record-field access uses the same layout, no-wrap and permission
rules as the IR, independently of the scalar temporaries chosen by the producer. -/
theorem token_address_surface (a : EntryInput) (ctx : Surface.Context) (i : Nat)
    (field : String) (fld : Field) (buf : ctx.buffer "toks" = .ok (tokenBuffer a))
    (lookup : tokenLayout.fields.find? (·.name == field) = some fld)
    (hi : i < a.tokenCapacity) (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64)
    (align : a.tokens.toNat % 4 = 0) :
    address layouts ctx "toks" i field true = .ok (tokenBuffer a,fld,tokenAddress a i fld.offset) := by
  have mem : fld ∈ tokenLayout.fields := List.mem_of_find?_eq_some lookup
  have off : fld.offset ≤ 12 ∧ fld.ty.bytes = 4 := by
    simp only [tokenLayout,List.mem_cons,List.mem_nil_iff,or_false] at mem
    rcases mem with rfl | rfl | rfl | rfl <;> exact ⟨by decide,rfl⟩
  have ix : i < 2^64 := by omega
  have bound : a.tokens.toNat+i*16+fld.offset+fld.ty.bytes ≤ 2^64 := by omega
  simp only [address,buf,lift,Except.mapError,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have layout : (memoryProgram layouts).layout "Token" = .ok tokenLayout := rfl
  simp [accessAddress,layout,show tokenLayout.valid = true from rfl,
    show tokenLayout.stride = 16 from rfl,show tokenLayout.alignment = 4 from rfl,Frame.buffer,tokenBuffer,Option.toExcept,List.find?,lookup,
    Validator.Showcase.FragmentV1.eval,Value.asNat,Width.bits,Nat.mod_eq_of_lt ix,
    Bind.bind,Except.bind,Pure.pure,Except.pure,hi,nowrap,align,bound,tokenAddress,
    show (BufferRole.tokens == .source) = false from rfl,
    show (BufferRole.tokens == .constant) = false from rfl,
    show (BufferRole.tokens != .source) = true from rfl,
    show (BufferRole.tokens != .constant) = true from rfl]

/-- One generic store rule, including target-before-RHS evaluation. It applies
to each memory-record field rather than recognizing `emit`. -/
theorem record_store_scalarization (ctx : Surface.Context) (idx rhs : Surface.Expr)
    (i : Nat) (buffer field : String) (b : Buffer) (fld : Field) (addr : Addr) (value : Value)
    (integer : Surface.eval layouts p fuel ctx idx = .ok (Val.nat .size i)) (hi : i < 2^64)
    (target : address layouts ctx buffer i field true = .ok (b,fld,addr))
    (rhsEval : Surface.eval layouts p fuel ctx rhs = .ok (.scalar .u32 value))
    (typed : fld.ty.accepts value = true)
    (rest : ErasedExec layouts p ss
      {ctx with heap := ({ctx.heap with mem := value.write ctx.heap.mem addr}).markInitialized addr fld.ty.bytes} flow final) :
    ErasedExec layouts p (.set (.element buffer idx field) rhs :: ss) ctx flow final := by
  apply ErasedExec.set (fuel := fuel) (dst := .memory b fld addr) (v := .scalar .u32 value)
    (middle := {ctx with heap := ({ctx.heap with mem := value.write ctx.heap.mem addr}).markInitialized addr fld.ty.bytes})
  · simp [place,integer,Val.nat,Val.asNat,Value.asNat,IntTy.width,Width.bits,
      Nat.mod_eq_of_lt hi,Surface.lift,Except.mapError,Bind.bind,Except.bind,Pure.pure,Except.pure,target]
  · exact rhsEval
  · simp [Target.write,typed,Bind.bind,Except.bind,Pure.pure,Except.pure]
  · exact rest

end S6.Pilot
