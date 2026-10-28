import S6.LexSpans.Entry
import S6.ScanLine.Arithmetic
import S6.ScanLine.Prefix

/-!
[inferred] The five assertions are evaluated on the actual parameter Scope.
They preserve its permissions, memory, initialization and record representation.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — discharge the public source assertions.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

variable {layouts : List Layout} {p : Surface.Program}

namespace Prefix

theorem assertion (test : ExprPath layouts p e s (.bool true) t)
    (rest : ScanLine.Prefix layouts p ss t flow final) :
    ScanLine.Prefix layouts p (.assert_ e::ss) s flow final := by
  intro suffix out done tail stack
  exact .next rfl (path_trans (test (.assertion (ss++suffix)::stack))
    (.next rfl (rest suffix out done tail stack)))

end Prefix

theorem size_mul_path (left : ExprPath layouts p lhs s (Val.nat .size x) s)
    (right : ExprPath layouts p rhs s (Val.nat .size y) s)
    (hx : x < 2^64) (hy : y < 2^64) (bound : x*y ≤ IntTy.size.max) :
    ExprPath layouts p (.binary .mul lhs rhs) s (Val.nat .size (x*y)) s := by
  apply ExprPath.binary left right rfl rfl
  simp [checkedBinary,Val.nat,Value.asNat,IntTy.signed,IntTy.width,Width.bits,
    lift,Except.mapError,Bind.bind,Except.bind,Pure.pure,Except.pure,
    Nat.mod_eq_of_lt hx,Nat.mod_eq_of_lt hy,bound,show (IntTy.size != .size) = false from rfl]

/-- Source n and descriptor bounds, with the same capacities as the S3 entry. -/
theorem source_assertions (contract : LexSpansEntry a c entry) :
    ScanLine.Prefix fullLayouts fullProgram (lexSpans.body.take 5) entry .normal entry := by
  obtain ⟨buffers,inputs,source,tokens,refs,levels,saved,n,cap,locals,free,heap⟩ := contract
  have hn : a.n ≤ 16777214 := buffers.1.1.1
  have hc : 2*a.n+1 ≤ a.tokenCapacity := buffers.1.1.2.1
  have hcap : a.tokenCapacity < 2^53 := buffers.1.1.2.2.1
  have n64 : a.n < 2^64 := by omega
  have cap64 : a.tokenCapacity < 2^64 := by omega
  have len64 : a.n+64 < 2^64 := by omega
  have nPath := ExprPath.var (layouts := fullLayouts) (p := fullProgram) n
  have capPath := ExprPath.var (layouts := fullLayouts) (p := fullProgram) cap
  have maxPath := ExprPath.num (layouts := fullLayouts) (p := fullProgram) (s := entry) (k := .size) (n := 16777214) (by decide)
  have first : ExprPath fullLayouts fullProgram (.binary .le (.var "n") (.num .size 16777214)) entry (.bool true) entry := by
    exact expr_result (ExprPath.nat_binary nPath maxPath rfl rfl n64 (by decide) (op := .le) rfl) (by simp [hn])
  have nPlus : ExprPath fullLayouts fullProgram (.binary .add (.var "n") (.num .size 64)) entry (Val.nat .size (a.n+64)) entry :=
    size_add nPath (ExprPath.num (by decide)) (by change a.n+64 ≤ 9007199254740991; omega)
  have bufferLength := ExprPath.len (layouts := fullLayouts) (p := fullProgram) source (by change a.n+64 ≤ 9007199254740991; omega)
  have padded := expr_result (other := .bool true) (ExprPath.nat_binary bufferLength nPlus rfl rfl len64 len64 (op := .eq) rfl) (by simp [sourceBuffer])
  have tokenLength := ExprPath.len (layouts := fullLayouts) (p := fullProgram) tokens (by change a.tokenCapacity ≤ 9007199254740991; omega)
  have capEnough := expr_result (other := .bool true) (ExprPath.nat_binary tokenLength capPath rfl rfl cap64 cap64 (op := .ge) rfl) (by simp [Simple.tokenBuffer])
  have twice := size_mul_path nPath (ExprPath.num (k := .size) (n := 2) (by decide)) n64 (by decide) (by change a.n*2 ≤ 9007199254740991; omega)
  have plusOne := size_add twice (ExprPath.num (k := .size) (n := 1) (by decide)) (by change a.n*2+1 ≤ 9007199254740991; omega)
  have required := expr_result (other := .bool true) (ExprPath.nat_binary capPath plusOne rfl rfl cap64 (by change a.n*2+1 < 2^64; omega) (op := .ge) rfl)
    (by simp [show a.tokenCapacity ≥ a.n*2+1 by omega])
  have tokenCaps := ExprPath.andThen capEnough required
  have refLength := ExprPath.len (layouts := fullLayouts) (p := fullProgram) refs (by simp [refusalBuffer,levelBuffer,savedBuffer,IntTy.max,IntTy.width,Width.bits])
  have refCaps := expr_result (other := .bool true) (ExprPath.nat_binary refLength (ExprPath.num (k := .size) (n := 20) (by simp [refusalBuffer,levelBuffer,savedBuffer,IntTy.max,IntTy.width,Width.bits])) rfl rfl (by simp [refusalBuffer,levelBuffer,savedBuffer,IntTy.max,IntTy.width,Width.bits]) (by simp [refusalBuffer,levelBuffer,savedBuffer,IntTy.max,IntTy.width,Width.bits]) (op := .ge) rfl) (by simp [refusalBuffer,levelBuffer,savedBuffer,IntTy.max,IntTy.width,Width.bits])
  have levelLength := ExprPath.len (layouts := fullLayouts) (p := fullProgram) levels (by simp [refusalBuffer,levelBuffer,savedBuffer,IntTy.max,IntTy.width,Width.bits])
  have savedLength := ExprPath.len (layouts := fullLayouts) (p := fullProgram) saved (by simp [refusalBuffer,levelBuffer,savedBuffer,IntTy.max,IntTy.width,Width.bits])
  have levelCaps := expr_result (other := .bool true) (ExprPath.nat_binary levelLength (ExprPath.num (k := .size) (n := 5793) (by simp [refusalBuffer,levelBuffer,savedBuffer,IntTy.max,IntTy.width,Width.bits])) rfl rfl (by simp [refusalBuffer,levelBuffer,savedBuffer,IntTy.max,IntTy.width,Width.bits]) (by simp [refusalBuffer,levelBuffer,savedBuffer,IntTy.max,IntTy.width,Width.bits]) (op := .ge) rfl) (by simp [refusalBuffer,levelBuffer,savedBuffer,IntTy.max,IntTy.width,Width.bits])
  have savedCaps := expr_result (other := .bool true) (ExprPath.nat_binary savedLength (ExprPath.num (k := .size) (n := 5793) (by simp [refusalBuffer,levelBuffer,savedBuffer,IntTy.max,IntTy.width,Width.bits])) rfl rfl (by simp [refusalBuffer,levelBuffer,savedBuffer,IntTy.max,IntTy.width,Width.bits]) (by simp [refusalBuffer,levelBuffer,savedBuffer,IntTy.max,IntTy.width,Width.bits]) (op := .ge) rfl) (by simp [refusalBuffer,levelBuffer,savedBuffer,IntTy.max,IntTy.width,Width.bits])
  exact Prefix.assertion first (Prefix.assertion padded (Prefix.assertion tokenCaps
    (Prefix.assertion refCaps (Prefix.assertion (ExprPath.andThen levelCaps savedCaps) ScanLine.Prefix.nil))))

#print axioms source_assertions
end S6.LexSpans
