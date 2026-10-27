import S6.SurfaceFrame
import S6.SurfacePaths

-- @ref LLP 0002.003.001#8-the-s6-pilot — repair frame's source proof against the permission-carrying machine.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Surface Validator.Showcase.FragmentV1.Lexer
open Validator.Showcase.FragmentV1.Lexer.Simple Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

/-- Scalar parameters remain readonly throughout the actual source body. -/
def frameScope (a : EntryInput) (heap : State) (index : Nat) (depth : BitVec 32)
    (readonly : List String) : Scope := ⟨frameContext a heap index depth,[],readonly⟩

theorem frame_store_path (a : EntryInput) (heap : State) (index : Nat) (depth : BitVec 32)
    (field : String) (off : Nat) (rhs : Surface.Expr) (value : BitVec 32) (readonly : List String)
    (hi : index < a.tokenCapacity) (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64)
    (align : a.tokens.toNat % 4 = 0)
    (lookup : tokenLayout.fields.find? (·.name == field) = some (tokenField field off))
    (rhsPath : ExprPath layouts p rhs (frameScope a heap index depth readonly)
      (.scalar .u32 (.bits .w32 value)) (frameScope a heap index depth readonly))
    (rest : BodyPath layouts p ss (frameScope a
      (storedState heap (tokenBuffer a) (tokenField field off) (tokenAddress a index off)
        (.bits .w32 value) default) index depth readonly) flow final) :
    BodyPath layouts p (.set (.element "toks" (.var "at") field) rhs :: ss)
      (frameScope a heap index depth readonly) flow final := by
  apply BodyPath.setElement (iv := Val.nat .size index) (n := index)
    (buf := tokenBuffer a) (fld := tokenField field off) (addr := tokenAddress a index off)
    (v := .scalar .u32 (.bits .w32 value))
  · exact ExprPath.var (by rfl)
  · simp [Val.nat,Val.asNat,Value.asNat,IntTy.width,Width.bits,Nat.mod_eq_of_lt (show index < 2^64 by omega),Pure.pure,Except.pure]
  · exact token_address_surface a _ index field _ (by rfl) lookup hi nowrap align
  · exact rhsPath
  · rfl
  · exact rest

theorem frame_source_path (a : EntryInput) (heap : State) (index : Nat) (depth : BitVec 32)
    (readonly : List String) (hi : index < a.tokenCapacity)
    (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64) (align : a.tokens.toNat % 4 = 0) :
    BodyPath layouts p frame.body (frameScope a heap index depth readonly) .normal
      (frameScope a (frameModel a heap index depth) index depth readonly) := by
  change BodyPath layouts p [_,_,_,_] _ _ _
  apply frame_store_path (field := "start") (off := 0) (value := depth)
    (hi := hi) (nowrap := nowrap) (align := align) (lookup := by rfl)
    (rhsPath := ExprPath.var (by rfl))
  apply frame_store_path (field := "end") (off := 4) (value := 0)
    (hi := hi) (nowrap := nowrap) (align := align) (lookup := by rfl)
    (rhsPath := ExprPath.num (by decide))
  apply frame_store_path (field := "line") (off := 8) (value := 0)
    (hi := hi) (nowrap := nowrap) (align := align) (lookup := by rfl)
    (rhsPath := ExprPath.num (by decide))
  apply frame_store_path (field := "col_kind") (off := 12) (value := 0)
    (hi := hi) (nowrap := nowrap) (align := align) (lookup := by rfl)
    (rhsPath := ExprPath.num (by decide))
  exact BodyPath.nil

#print axioms frame_source_path
end S6.Pilot
