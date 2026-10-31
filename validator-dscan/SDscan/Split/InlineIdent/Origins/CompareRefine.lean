import SDscan.Split.InlineIdent.Origins.Refine

/-! [inferred] An actual unsigned order soundly narrows comparison operands.
-- @ref LLP 0002.003#34-producers — both ghost snapshots and still-live operands support the refinement.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem origin_read_operand_holds (a : EntryInput) (host : Addr) (facts : OriginState) (s : Arm64.State)
    (holds : OriginRegistersHold a host facts s) (operand : OriginOperand) :
    (originReadOperand facts operand).Holds a host (operand.value s) := by
  cases operand with
  | reg r => exact holds.2 r
  | literal value =>
    simpa only [originReadOperand,OriginOperand.value,BitVec.ofNat_toNat,BitVec.setWidth_eq] using
      origin_literal_holds a host value.toNat value.isLt

theorem origin_optional_operand_holds (a : EntryInput) (host : Addr) (facts : OriginState) (s : Arm64.State)
    (holds : OriginRegistersHold a host facts s) (operand : Option OriginOperand) (fallback : OriginFact) (value : Addr)
    (ghost : fallback.Holds a host value)
    (reference : ∀ op, operand = some op → op.value s = value) :
    (operand.map (originReadOperand facts) |>.getD fallback).Holds a host value := by
  cases found : operand with
  | none => exact ghost
  | some op =>
    have actual := origin_read_operand_holds a host facts s holds op
    exact reference op found ▸ actual

theorem origin_refined_upper (a : EntryInput) (host left right : Addr) (lhs rhs : OriginFact) (distance : Nat)
    (leftHolds : lhs.Holds a host left) (rightHolds : rhs.Holds a host right)
    (order : left.toNat+distance ≤ right.toNat) :
    OriginFact.Holds a host
      {lhs with
        upper := originOptionalMin lhs.upper (rhs.upper.map (·-distance))
        nUpper := originOptionalMin lhs.nUpper (rhs.nUpper.map (·-(distance : Int)))} left := by
  have extra : OriginFact.Holds a host
      {upper := rhs.upper.map (·-distance),nUpper := rhs.nUpper.map (·-(distance : Int))} left := by
    refine ⟨?_,Nat.zero_le _,?_,?_⟩
    · intros; contradiction
    · intro bound found
      cases known : rhs.upper with
      | none => simp [known] at found
      | some upper =>
        have same : upper-distance = bound := by simpa [known] using found
        have maximum := rightHolds.2.2.1 upper known
        omega
    · intro bound found
      cases known : rhs.nUpper with
      | none => simp [known] at found
      | some upper =>
        have same : upper-(distance : Int) = bound := by simpa [known] using found
        have maximum := rightHolds.2.2.2 upper known
        omega
  have result := origin_meet_holds a host left lhs _ leftHolds extra
  simpa only [originMeetFact,Option.orElse_none,Nat.max_eq_left (Nat.zero_le lhs.lower)] using result

theorem origin_refined_lower (a : EntryInput) (host left right : Addr) (lhs rhs : OriginFact) (distance : Nat)
    (leftHolds : lhs.Holds a host left) (rightHolds : rhs.Holds a host right)
    (order : left.toNat+distance ≤ right.toNat) :
    OriginFact.Holds a host {rhs with lower := max rhs.lower (lhs.lower+distance)} right := by
  have extra : OriginFact.Holds a host {lower := lhs.lower+distance} right := by
    refine ⟨?_,?_,?_,?_⟩
    · intros; contradiction
    · change lhs.lower+distance ≤ right.toNat
      have minimum := leftHolds.2.1
      omega
    · intros; contradiction
    · intros; contradiction
  have result := origin_meet_holds a host right rhs _ rightHolds extra
  cases upper : rhs.upper <;> cases nUpper : rhs.nUpper <;>
    simpa only [originMeetFact,Option.orElse_none,originOptionalMin,upper,nUpper] using result

def originSetMaybe (facts : OriginState) (operand : Option OriginOperand) (fact : OriginFact) : OriginState :=
  match operand with | none => facts | some op => originSetOperand facts op fact

theorem origin_set_optional_core (a : EntryInput) (host : Addr) (facts : OriginState) (s : Arm64.State)
    (holds : OriginCoreHolds a host facts s) (operand : Option OriginOperand) (fact : OriginFact) (value : Addr)
    (reference : ∀ op, operand = some op → op.value s = value) (valueHolds : fact.Holds a host value) :
    OriginCoreHolds a host (originSetMaybe facts operand fact) s := by
  cases found : operand with
  | none => exact holds
  | some op =>
    apply origin_set_operand_core a host facts s holds op fact
    rw [reference op found]
    exact valueHolds

theorem origin_refine_le_core (a : EntryInput) (host : Addr) (facts : OriginState) (s : Arm64.State)
    (holds : OriginCoreHolds a host facts s) (left right : Option OriginOperand)
    (leftFact rightFact : OriginFact) (lhs rhs : Addr) (strict : Bool)
    (leftHolds : leftFact.Holds a host lhs) (rightHolds : rightFact.Holds a host rhs)
    (leftRef : ∀ op, left = some op → op.value s = lhs)
    (rightRef : ∀ op, right = some op → op.value s = rhs)
    (order : lhs.toNat+(if strict then 1 else 0) ≤ rhs.toNat) :
    OriginCoreHolds a host (originRefineLe facts left right leftFact rightFact strict) s := by
  have first := origin_optional_operand_holds a host facts s holds.1 left leftFact lhs leftHolds leftRef
  have second := origin_optional_operand_holds a host facts s holds.1 right rightFact rhs rightHolds rightRef
  have upper := origin_refined_upper a host lhs rhs _ _ _ first second order
  have lower := origin_refined_lower a host lhs rhs _ _ _ first second order
  let lhsFact := (left.map (originReadOperand facts)).getD leftFact
  let rhsFact := (right.map (originReadOperand facts)).getD rightFact
  let distance : Nat := if strict then 1 else 0
  let newLeft : OriginFact := {lhsFact with
    upper := originOptionalMin lhsFact.upper (rhsFact.upper.map (·-distance))
    nUpper := originOptionalMin lhsFact.nUpper (rhsFact.nUpper.map (·-(distance : Int)))}
  let newRight : OriginFact := {rhsFact with lower := max rhsFact.lower (lhsFact.lower+distance)}
  have next := origin_set_optional_core a host facts s holds left newLeft lhs leftRef upper
  have result := origin_set_optional_core a host (originSetMaybe facts left newLeft) s next right newRight rhs rightRef lower
  cases left <;> cases right <;>
    simpa only [originRefineLe,originSetMaybe,lhsFact,rhsFact,distance,newLeft,newRight,
      Option.map_none,Option.map_some,Option.getD_none,Option.getD_some] using result

#print axioms origin_refine_le_core
end SDscan.Split.InlineIdent
