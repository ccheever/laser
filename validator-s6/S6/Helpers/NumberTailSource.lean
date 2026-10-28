import S6.Helpers.NumberPaddingSource
import S6.Helpers.Completion

-- @ref LLP 0002.003.001#8-the-s6-pilot — exact final source order and comparison results, including all early returns.
namespace S6.Pilot.NumberJoint
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
open ScopedReplay
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {loans : List String} [ClearLoans loans]

theorem tail_source_path (reads : SignedBindings ctx s negative finish exponent)
    (digits : s.integerDigits≤16777214) (zeros : s.zeros≤16777214) (sig : s.significant≤16777214)
    (cmpLo : -1≤s.comparison) (cmpHi : s.comparison≤1) (expLo : -655359≤exponent) (expHi : exponent≤655359) :
    ∃ final, final.heap=ctx.heap ∧ TemplateCompletion (writes := exponentWrites) (loans := loans) fullLayouts fullProgram
      numberTail ctx (.returned (.bool (numberAnswer s exponent))) final := by
  have dr : SignedRange (s.integerDigits : Int) := by constructor <;> omega
  have zr : SignedRange (s.zeros : Int) := by constructor <;> omega
  have cr : SignedRange s.comparison := by constructor <;> omega
  have er : SignedRange exponent := by constructor <;> omega
  have subr : SignedRange ((s.integerDigits : Int)-s.zeros) := by constructor <;> omega
  have or : SignedRange (numberOrder s exponent) := by simp only [numberOrder,numberDifference];constructor <;> omega
  have orderValue : PureValue (loans := loans) fullLayouts fullProgram ctx
      (.binary .add (.binary .sub (.var "integer_digits") (.var "zeros")) (.var "exponent")) (signedVal (numberOrder s exponent)) :=
    pure_i64_add (loans := loans) (ls := fullLayouts) (p := fullProgram)
      (pure_i64_sub (loans := loans) (ls := fullLayouts) (p := fullProgram)
        (PureValue.var (loans := loans) reads.counters.digits) (PureValue.var (loans := loans) reads.counters.zeros) dr zr subr)
      (PureValue.var (loans := loans) reads.exponent) subr er or
  let orderCtx := ctx.set "order" (signedVal (numberOrder s exponent))
  have counters : MantissaBindings orderCtx {s with pos := finish} := reads.counters.aux "order" _ (by simp)
  have orderRead : orderCtx.read "order" = .ok (signedVal (numberOrder s exponent)) := by simp [orderCtx,signedVal]
  have orderPrefix : TemplateReplay (writes := exponentWrites) (loans := loans) fullLayouts fullProgram
      [.binding false "order" none (.binary .add (.binary .sub (.var "integer_digits") (.var "zeros")) (.var "exponent"))] ctx .normal orderCtx :=
    TemplateReplay.binding orderValue (TemplateReplay.nil (writes := exponentWrites) (loans := loans))
  have orderTest : PureValue (loans := loans) fullLayouts fullProgram orderCtx (.binary .ne (.var "order") (.num .i64 309))
      (.bool (numberOrder s exponent !=309)) :=
    pure_signed_binary (loans := loans) (ls := fullLayouts) (p := fullProgram) (x := numberOrder s exponent) (y := 309) (op := .ne)
      (PureValue.var (loans := loans) orderRead) (pure_signed_num (loans := loans) 309 (by decide)) or (by constructor <;> decide) rfl rfl rfl
  by_cases different : numberOrder s exponent≠309
  · have flag : (numberOrder s exponent !=309)=true := by simp [different]
    refine ⟨orderCtx,rfl,orderPrefix.prepend_completion ?_⟩
    apply TemplateCompletion.branch orderTest
    simp only [flag,ite_true,List.append_eq,List.cons_append,List.nil_append]
    apply TemplateCompletion.of_replay
    apply TemplateReplay.earlyReturn (loans := loans) (writes := exponentWrites)
    have value : PureValue (loans := loans) fullLayouts fullProgram orderCtx (.binary .gt (.var "order") (.num .i64 309))
        (.bool (decide (numberOrder s exponent>309))) :=
      pure_signed_binary (loans := loans) (ls := fullLayouts) (p := fullProgram) (x := numberOrder s exponent) (y := 309) (op := .gt)
        (PureValue.var (loans := loans) orderRead) (pure_signed_num (loans := loans) 309 (by decide)) or (by constructor <;> decide) rfl rfl rfl
    simpa only [numberAnswer,flag,ite_true] using value
  · have same : numberOrder s exponent=309 := by omega
    have flag : (numberOrder s exponent !=309)=false := by simp [same]
    have padTest : PureValue (loans := loans) fullLayouts fullProgram orderCtx
        (.binary .andThen (.binary .eq (.var "comparison") (.num .i64 0)) (.binary .lt (.var "significant") (.num .size 309)))
        (.bool (decide (s.comparison=0 ∧ s.significant<309))) := by
      have raw := pure_andThen (loans := loans) (ls := fullLayouts) (p := fullProgram)
        (signed_eq_path (loans := loans) (ls := fullLayouts) (p := fullProgram) (y := 0)
          (PureValue.var (loans := loans) counters.comparison) (pure_signed_num (loans := loans) 0 (by decide)) cr (by constructor <;> decide))
        (pure_nat_lt (loans := loans) (ls := fullLayouts) (p := fullProgram) (PureValue.var (loans := loans) counters.significant)
          (PureValue.num (loans := loans) (layouts := fullLayouts) (p := fullProgram) (n := 309) (by decide))
          (by change s.significant<2^64;omega) (by decide))
      exact raw.trans (by by_cases eq : s.comparison=0 <;> by_cases lt : s.significant<309 <;> simp [eq,lt])
    by_cases pad : s.comparison=0 ∧ s.significant<309
    · obtain ⟨final,heap,loop⟩ := padding_header_false (loans := loans) orderCtx counters.significant pad.2
        [.result (.binary .ge (.var "comparison") (.num .i64 0))] (previous := none) (by simp)
      refine ⟨final,heap,orderPrefix.prepend_completion ?_⟩
      apply TemplateCompletion.branch orderTest
      simp only [flag,Bool.false_eq_true,ite_false,List.append_eq,List.nil_append]
      apply TemplateCompletion.branch padTest
      simp only [pad,decide_true,ite_true,List.append_eq,List.cons_append,List.nil_append]
      have replay := TemplateReplay.annotatedLoop (loans := loans) (writes := exponentWrites)
        (padding_invariant_path (loans := loans) (significant := s.significant) counters.significant (by omega)) loop
      have complete := TemplateCompletion.of_replay replay
      simpa only [pad,and_self,decide_true,beq_self_eq_true,Bool.true_and,List.append_eq,List.cons_append,List.nil_append,numberAnswer,same,bne_self_eq_false,Bool.false_eq_true,ite_false,
        show (s.comparison==0 && s.significant<309)=true by simp [pad.1,pad.2],ite_true] using complete
    · refine ⟨orderCtx,rfl,orderPrefix.prepend_completion ?_⟩
      apply TemplateCompletion.branch orderTest
      simp only [flag,Bool.false_eq_true,ite_false,List.append_eq,List.nil_append]
      apply TemplateCompletion.branch padTest
      simp only [pad,decide_false,Bool.false_eq_true,ite_false,List.append_eq,List.nil_append]
      apply TemplateCompletion.result
      have value : PureValue (loans := loans) fullLayouts fullProgram orderCtx (.binary .ge (.var "comparison") (.num .i64 0))
          (.bool (decide (s.comparison≥0))) :=
        pure_signed_binary (loans := loans) (ls := fullLayouts) (p := fullProgram) (x := s.comparison) (y := 0) (op := .ge)
          (PureValue.var (loans := loans) counters.comparison) (pure_signed_num (loans := loans) 0 (by decide)) cr (by constructor <;> decide) rfl rfl rfl
      have no : (s.comparison==0 && s.significant<309)=false := by
        apply Bool.eq_false_iff.mpr
        intro both
        have pair : (s.comparison==0)=true ∧ decide (s.significant<309)=true := by simpa only [Bool.and_eq_true] using both
        exact pad ⟨beq_iff_eq.mp pair.1,of_decide_eq_true pair.2⟩
      simpa only [numberAnswer,same,bne_self_eq_false,Bool.false_eq_true,ite_false,no] using value

#print axioms tail_source_path
end S6.Pilot.NumberJoint
