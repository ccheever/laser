import S6.LexSpans.LevelMemory
import S6.LexSpans.SourceHeader
import Validator.Showcase.LexerCore.RootRecovery.RefusalModel

/-!
[inferred] Full-layout Refusal addresses and checked field stores at
arbitrary actual root Scopes, retaining all caller locals and permissions.
-- @ref LLP 0002.003.001#8-the-s6-pilot — actual refusal-record memory boundary.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option maxHeartbeats 10000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {ctx : Surface.Context} {s : Scope}

def refusalAddress (a : EntryInput) (i off : Nat) : Addr :=
  BitVec.ofNat 64 (a.refusals.toNat+i*12+off)

theorem full_refusal_address
    (read : ctx.buffer "refs" = .ok (refusalBuffer a))
    (lookup : refusalLayout.fields.find? (·.name == field) = some fld)
    (inside : index < 20) (nowrap : a.refusals.toNat+20*12 ≤ 2^64)
    (alignment : a.refusals.toNat % 4 = 0)
    (initialized : write = false → initializedRange ctx.heap (refusalAddress a index fld.offset) fld.ty.bytes = true) :
    address fullLayouts ctx "refs" index field write =
      .ok (refusalBuffer a,fld,refusalAddress a index fld.offset) := by
  have member := List.mem_of_find?_eq_some lookup
  have endBound : a.refusals.toNat+index*12+fld.offset+fld.ty.bytes ≤ 2^64 := by
    simp only [refusalLayout,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl <;> simp only [Field.offset,Ty.bytes,Width.bits] <;> omega
  have indexSmall : index < 2^64 := by omega
  have layout : (memoryProgram fullLayouts).layout "Refusal" = .ok refusalLayout := rfl
  have valid : refusalLayout.valid = true := rfl
  have nat : (Value.bits .w64 (BitVec.ofNat 64 index)).asNat = .ok index := by
    simp [Value.asNat,Width.bits,Nat.mod_eq_of_lt indexSmall,Pure.pure,Except.pure]
  simp only [address,read,accessAddress,refusalBuffer,Frame.buffer,List.find?,beq_self_eq_true,
    Bool.true_eq_false,↓reduceIte,Surface.lift,Except.mapError,Bind.bind,Except.bind,Pure.pure,Except.pure,
    Option.toExcept,layout,valid,Bool.not_true,Bool.false_eq_true,lookup,
    Validator.Showcase.FragmentV1.eval,nat]
  cases write with
  | false =>
    simp [refusalLayout,inside,nowrap,alignment,endBound,refusalAddress,
      Bind.bind,Except.bind,Pure.pure,Except.pure]
    exact initialized rfl
  | true =>
    simp [refusalLayout,inside,nowrap,alignment,endBound,refusalAddress,
      show (BufferRole.refusals == .source) = false from rfl,
      show (BufferRole.refusals == .constant) = false from rfl,
      show (BufferRole.refusals != .source) = true from rfl,
      show (BufferRole.refusals != .constant) = true from rfl,
      Bind.bind,Except.bind,Pure.pure,Except.pure]


theorem refusal_store_source (params : Parameters a scope)
    (lookup : refusalLayout.fields.find? (·.name == field) = some (RootSplit.Recovery.refField field off))
    (inside : i < 20) (nowrap : a.refusals.toNat+20*12 ≤ 2^64)
    (alignment : a.refusals.toNat % 4 = 0)
    (integer : ExprPath fullLayouts fullProgram indexExpr scope (Val.nat .size i) scope)
    (rhs : ExprPath fullLayouts fullProgram rhsExpr scope (.scalar .u32 (.bits .w32 value)) scope) :
    ScanLine.Prefix fullLayouts fullProgram [.set (.element "refs" indexExpr field) rhsExpr] scope .normal
      (storeField scope (refusalAddress a i off) (RootSplit.Recovery.refField field off) (.bits .w32 value)) := by
  intro suffix flow final rest
  apply BodyPath.setElement integer (nat_value .size i (by change i < 2^64; omega))
    (full_refusal_address (buffer_of_machine_read params.refs) lookup inside nowrap alignment (write := true) (by intro bad; cases bad)) rhs
    (storeField_scalar rfl)
  exact rest

#print axioms full_refusal_address
end S6.LexSpans
