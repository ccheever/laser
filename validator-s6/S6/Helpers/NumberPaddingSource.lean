import S6.Helpers.NumberExponentHistory
import S6.Helpers.NumberPaddingIR

-- @ref LLP 0002.003.001#8-the-s6-pilot — the source padding loop returns false by the same final-threshold argument as the IR.
namespace S6.Pilot.NumberJoint
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
open ScopedReplay
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {loans : List String} [ClearLoans loans]

theorem padding_invariant_path (read : ctx.read "significant" = .ok (Val.nat .size significant)) (bound : significant≤309) :
    PureClauses (loans := loans) fullLayouts fullProgram ctx paddingInvariant := by
  intro clause member
  have same : clause = .binary .le (.var "significant") (.num .size 309) := by simpa only [paddingInvariant,List.mem_singleton] using member
  subst clause
  exact (pure_nat_le (loans := loans) (ls := fullLayouts) (p := fullProgram) (PureValue.var (loans := loans) read)
    (PureValue.num (loans := loans) (layouts := fullLayouts) (p := fullProgram) (by decide))
    (by change significant<2^64;omega) (by decide)).trans (by simp [bound])

theorem padding_header_false (ctx : Surface.Context) (read : ctx.read "significant" = .ok (Val.nat .size significant))
    (less : significant<309) (rest : List Surface.Stmt)
    (valid : (decide ((309-significant : Nat) < (0 : Int)) || previous.any (fun old => (((309-significant : Nat) : Int) >= old)))=false) :
    ∃ final, final.heap=ctx.heap ∧
      LoopReplay (writes := exponentWrites) (loans := loans) fullLayouts fullProgram paddingCondition paddingInvariant paddingRank paddingBody rest
        previous ctx (.returned (.bool false)) final := by
  generalize rankEq : 309-significant = measure
  induction measure using Nat.strongRecOn generalizing ctx significant previous with
  | ind measure ih =>
    have test : PureValue (loans := loans) fullLayouts fullProgram ctx paddingCondition (.bool true) := (pure_nat_lt (loans := loans) (ls := fullLayouts) (p := fullProgram)
      (PureValue.var (loans := loans) read) (PureValue.num (loans := loans) (layouts := fullLayouts) (p := fullProgram) (n := 309) (by decide))
      (by change significant<2^64;omega) (by decide)).trans (by simp [less])
    have rank : PureValue (loans := loans) fullLayouts fullProgram ctx paddingRank (Val.nat .size (309-significant)) :=
      pure_nat_sub (loans := loans) (ls := fullLayouts) (p := fullProgram)
        (PureValue.num (loans := loans) (layouts := fullLayouts) (p := fullProgram) (n := 309) (by decide))
        (PureValue.var (loans := loans) read) (by decide) (by change significant<2^64;omega) (by omega)
    have thresholdSmall : thresholdValue significant<256 := by rw [thresholdValue_digit];have b:=poolDigit_bound significant;omega
    have branch := pure_nat_ne (loans := loans) (ls := fullLayouts) (p := fullProgram)
      (threshold_call (loans := loans) (PureValue.var (loans := loans) (layouts := fullLayouts) (p := fullProgram) read) (by change significant<2^64;omega))
      (PureValue.num (loans := loans) (layouts := fullLayouts) (p := fullProgram) (n := 48) (by decide)) thresholdSmall (by decide)
    by_cases zero : thresholdValue significant=48
    · have beforeLast : significant<308 := by
        by_cases yes : significant<308
        · exact yes
        · have same : significant=308 := by omega
          exact False.elim (threshold_last (same ▸ zero))
      let next := ctx.set "significant" (Val.nat .size (significant+1))
      have nextRead : next.read "significant" = .ok (Val.nat .size (significant+1)) := by simp [next,Val.nat]
      have bodyPath : TemplateReplay (writes := exponentWrites) (loans := loans) fullLayouts fullProgram paddingBody ctx .normal next := by
        apply TemplateReplay.branch branch
        simp only [zero,bne_self_eq_false,Bool.false_eq_true,ite_false,List.append_eq,List.nil_append]
        exact TemplateReplay.add_local (loans := loans) (writes := exponentWrites) read
          (by change significant<2^64;omega) (by decide) (by decide) (by change significant+1≤9007199254740991;omega)
          (TemplateReplay.nil (loans := loans) (writes := exponentWrites)) (by decide)
      obtain ⟨final,heap,loop⟩ := ih (309-(significant+1)) (by omega) next nextRead (by omega)
        (previous := some ((309-significant : Nat) : Int)) (by
          change (decide (((309-(significant+1) : Nat) : Int)<0) || decide (((309-(significant+1) : Nat) : Int) >= ((309-significant : Nat) : Int)))=false
          simp [show ¬ (((309-(significant+1) : Nat) : Int)<0) by omega,
            show ¬ (((309-(significant+1) : Nat) : Int) >= ((309-significant : Nat) : Int)) by omega]
          omega) rfl
      refine ⟨final,heap,?_⟩
      exact LoopReplay.next test rank (size_asInt _ (by omega)) valid bodyPath (Or.inl rfl)
        (padding_invariant_path (loans := loans) nextRead (by omega)) loop
    · have flag : (thresholdValue significant !=48)=true := by simp [zero]
      have bodyPath : TemplateReplay (writes := exponentWrites) (loans := loans) fullLayouts fullProgram paddingBody ctx (.returned (.bool false)) ctx := by
        apply TemplateReplay.branch branch
        simp only [flag,ite_true,List.append_eq,List.cons_append,List.nil_append]
        exact TemplateReplay.earlyReturn (loans := loans) (writes := exponentWrites) (fun _ => ExprPath.boolean)
      exact ⟨ctx,rfl,LoopReplay.return_ test rank (size_asInt _ (by omega)) valid bodyPath⟩

#print axioms padding_invariant_path
#print axioms padding_header_false
end S6.Pilot.NumberJoint
