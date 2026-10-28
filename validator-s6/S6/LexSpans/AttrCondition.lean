import S6.LexSpans.AttrSetupJoint

/-!
[inferred] The frozen classification test is exactly the source disjunction;
32-bit equality is related to natural equality under the existing State bound.
-- @ref LLP 0002.003.001#8-the-s6-pilot — exact successful-line classification.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit RootSplit.Structural
open Hoare Hoare.Symbolic
set_option maxRecDepth 65536
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def attrConditionSource : Surface.Expr := .binary .orElse
  (.binary .ne (.field "s" "first") (.num .u32 1)) (.binary .ne (.field "s" "second") (.num .u32 33))
def attrStatementSource : Surface.Stmt := .branch attrConditionSource [.forRange "j" (.num .size 0) (.var "count") clearLevelSource] []

theorem word32_eq_iff (bound : x < 2^32) (literal : y < 2^32) :
    (BitVec.ofNat 32 x = BitVec.ofNat 32 y) ↔ x=y := by
  constructor
  · intro equal
    have same := congrArg BitVec.toNat equal
    simpa only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt bound,Nat.mod_eq_of_lt literal] using same
  · rintro rfl; rfl

theorem attr_condition_exact (first second : Nat) (firstBound : first < 2^32) (secondBound : second < 2^32) :
    ∃ env', Symbolic.exec LaserFragment.fn_935.locals keep Symbolic.noLengths
      [("s@5117.first",u32 first),("s@5117.second",u32 second)] attrPrep = .ok (env',none) ∧
      Symbolic.eval env' Symbolic.noLengths attrCond = .ok (.bool (decide (first≠1 ∨ second≠33))) := by
  have firstBits : (BitVec.ofNat 32 first = (1 : BitVec 32)) ↔ first=1 := word32_eq_iff firstBound (by decide)
  have secondBits : (BitVec.ofNat 32 second = (33 : BitVec 32)) ↔ second=33 := word32_eq_iff secondBound (by decide)
  by_cases ef : first=1
  all_goals by_cases es : second=33
  all_goals
    simp [attrPrep,attrCond,attributes,success,recovery,right,left,afterSnapshot,lineTail,body,outer,
      LaserFragment.fn_935,LaserFragment.stmt_935_0,Symbolic.exec,Symbolic.eval,Symbolic.read,
      keep,u32,Ty.accepts,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
      CoreRules.unsigned_eq,firstBits,secondBits,ef,es,Value.asBool,BEq.beq,instBEqWidth.beq,Width.bits]
  all_goals simp_all [Symbolic.read,Option.toExcept]

theorem attr_condition_source (view : RootView a c scope state count) :
    ExprPath fullLayouts fullProgram attrConditionSource scope (.bool (decide (state.first≠1 ∨ state.second≠33))) scope := by
  have firstBound : state.first < 2^32 := by have := view.ir.2.2.2.1.2.2.2.2.2.2.1; omega
  have secondBound : state.second < 2^32 := by have := view.ir.2.2.2.1.2.2.2.2.2.2.2; omega
  have first := nat_ne (layouts := fullLayouts) (p := fullProgram)
    (ExprPath.field (state_read (field := "first") view.fields (by rfl))) (ExprPath.num (k := .u32) (n := 1) (by decide)) firstBound (by decide)
  have second := nat_ne (layouts := fullLayouts) (p := fullProgram)
    (ExprPath.field (state_read (field := "second") view.fields (by rfl))) (ExprPath.num (k := .u32) (n := 33) (by decide)) secondBound (by decide)
  have value : ((state.first != 1) || (state.second != 33)) = decide (state.first≠1 ∨ state.second≠33) := by
    apply Bool.eq_iff_iff.mpr
    simp only [Bool.or_eq_true,bne_iff_ne,decide_eq_true_eq]
  simpa only [attrConditionSource,value] using ExprPath.orElse first second

#print axioms attr_condition_source
end S6.LexSpans
