import SClean.JointInterpretation
import SClean.SymbolicMemory

/-!
[inferred] Fresh names are local to a block and born at the current source
instruction. The checked symbolic step therefore cannot capture a later load
when its valuation is extended.
-- @ref LLP 0002.003#34-producers — preserve interpretation freshness through checker execution.
-/
namespace SClean.StepStability
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation
open Expressions (Term)
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def Pair (index : Nat) (values : Symbolic.Pair) : Prop := Stability.Values index values.source ∧ Stability.Values index values.target

theorem later (index : Nat) (values : Symbolic.Pair) (stable : Pair index values) : Pair (index+1) values :=
  ⟨OrdinaryStability.later index (index+1) (by omega) values.source stable.1,
    OrdinaryStability.later index (index+1) (by omega) values.target stable.2⟩

theorem ordinary (index : Nat) (instruction : Instr) (target : Option Instr) (values next : Symbolic.Pair)
    (stable : Pair index values) (checked : Symbolic.pairedOrdinary instruction target values = some next) : Pair (index+1) next := by
  unfold Symbolic.pairedOrdinary at checked
  cases source : Symbolic.ordinary instruction values.source with
  | none => simp only [source,Bind.bind,Option.bind] at checked; contradiction
  | some left =>
    cases targetResult : Symbolic.optional target values.target with
    | none => simp only [source,targetResult,Bind.bind,Option.bind] at checked; contradiction
    | some right =>
      simp only [source,targetResult,Bind.bind,Option.bind,Pure.pure,Option.some.injEq] at checked
      subst next
      apply later
      exact ⟨OrdinaryStability.ordinary index instruction values.source left stable.1 source,
        OrdinaryStability.optional index target values.target right stable.2 targetResult⟩

theorem reset (index : Nat) (side : Bool) (after : List Nat) (values : Nat → Term) (stable : Stability.Values index values) :
    Stability.Values (index+1) (StoreInterpretation.reset side index after values) := by
  intro q
  unfold StoreInterpretation.reset
  split
  · split
    · exact OrdinaryStability.fresh index 5 q (by decide)
    · cases side with
      | false => exact OrdinaryStability.fresh index 7 q (by decide)
      | true => exact OrdinaryStability.fresh index 6 q (by decide)
  · exact stable_mono index (index+1) (by omega) (values q) (stable q)

theorem dynamic_update (index kind location : Nat) (values : Nat → Term) (stable : Stability.Values index values)
    (dynamic : kind ∉ [0,1,3,4]) (destination : Nat) :
    Stability.Values (index+1) (Symbolic.update values destination (Symbolic.atom kind index location)) :=
  OrdinaryStability.update (index+1) values (OrdinaryStability.later index (index+1) (by omega) values stable)
    destination _ (OrdinaryStability.fresh index kind location dynamic)

theorem fixed_update (index kind : Nat) (values : Nat → Term) (stable : Stability.Values index values)
    (fixedKind : kind ∈ [0,1,3,4]) (destination : Nat) :
    Stability.Values (index+1) (Symbolic.update values destination (Symbolic.atom kind 0 0)) :=
  OrdinaryStability.update (index+1) values (OrdinaryStability.later index (index+1) (by omega) values stable)
    destination _ (input_stable _ _ (Or.inl fixedKind))

theorem preserved (index : Nat) (values next : Symbolic.Pair) (stable : Pair index values) (guard : Bool)
    (checked : (if guard then some values else none) = some next) : Pair (index+1) next := by
  cases guard <;> cases checked
  exact later index values stable

theorem branch (index : Nat) (after : List Nat) (link : Bool) (offset : Addr) (target : Option Instr)
    (values next : Symbolic.Pair) (stable : Pair index values)
    (checked : Symbolic.step index after (.branch link offset) target values = some next) : Pair (index+1) next := by
  cases link with
  | false => exact preserved index values next stable _ checked
  | true =>
    change (if Symbolic.branchCheck index (.branch true offset) target values then
      some ⟨Symbolic.update values.source 30 (Symbolic.atom 8 index 0),Symbolic.update values.target 30 (Symbolic.atom 9 index 0)⟩ else none) = some next at checked
    split at checked
    · cases checked
      exact ⟨dynamic_update index 8 0 values.source stable.1 (by decide) 30,
        dynamic_update index 9 0 values.target stable.2 (by decide) 30⟩
    · contradiction

theorem adr (index : Nat) (after : List Nat) (rd : Reg) (offset : Addr) (target : Option Instr)
    (values next : Symbolic.Pair) (stable : Pair index values)
    (checked : Symbolic.step index after (.adr false rd offset) target values = some next) : Pair (index+1) next := by
  simp only [Symbolic.step] at checked
  split at checked
  · split at checked
    · split at checked
      · cases checked
        exact ⟨fixed_update index 3 values.source stable.1 (by decide) rd.toNat,
          fixed_update index 4 values.target stable.2 (by decide) rd.toNat⟩
      · contradiction
    · contradiction
  · contradiction

theorem load (index : Nat) (after : List Nat) (size : Arm64.Size) (rt rn : Reg) (offset : Addr) (target : Option Instr)
    (values next : Symbolic.Pair) (stable : Pair index values)
    (checked : Symbolic.step index after (.memory true size rt rn (.offset offset)) target values = some next) : Pair (index+1) next := by
  rw [SymbolicMemory.load_eq] at checked
  unfold SymbolicMemory.load at checked
  by_cases direct : rn = 6
  · rw [if_pos direct] at checked
    exact ordinary index _ target values next stable checked
  · rw [if_neg direct] at checked
    split at checked
    · cases target with
      | none =>
        cases checked
        exact ⟨dynamic_update index 2 0 values.source stable.1 (by decide) rt.toNat,(later index values stable).2⟩
      | some instruction =>
        dsimp only at checked
        by_cases same : instruction = .memory true size rt rn (.offset offset)
        · rw [if_pos same] at checked
          split at checked
          · cases checked
            exact ⟨dynamic_update index 2 0 values.source stable.1 (by decide) rt.toNat,
              dynamic_update index 2 0 values.target stable.2 (by decide) rt.toNat⟩
          · contradiction
        · rw [if_neg same] at checked
          contradiction
    · contradiction

theorem store (index : Nat) (after : List Nat) (size : Arm64.Size) (rt rn : Reg) (offset : Addr) (target : Option Instr)
    (values next : Symbolic.Pair) (stable : Pair index values)
    (checked : Symbolic.step index after (.memory false size rt rn (.offset offset)) target values = some next) : Pair (index+1) next := by
  rw [SymbolicMemory.store_eq] at checked
  unfold SymbolicMemory.store at checked
  by_cases direct : rn = 6
  · rw [if_pos direct] at checked
    exact ordinary index _ target values next stable checked
  · rw [if_neg direct] at checked
    split at checked
    · cases target with
      | none => contradiction
      | some instruction =>
        dsimp only at checked
        by_cases same : instruction = .memory false size rt rn (.offset offset)
        · rw [if_pos same] at checked
          split at checked
          · cases checked
            exact ⟨reset index false after values.source stable.1,reset index true after values.target stable.2⟩
          · contradiction
        · rw [if_neg same] at checked
          contradiction
    · contradiction

theorem step (index : Nat) (after : List Nat) (instruction : Instr) (target : Option Instr)
    (values next : Symbolic.Pair) (stable : Pair index values)
    (checked : Symbolic.step index after instruction target values = some next) : Pair (index+1) next := by
  cases instruction with
  | branch link offset => exact branch index after link offset target values next stable checked
  | branchCond condition offset | compareBranch width nonzero register offset | testBranch nonzero register bit offset | branchReg register returned =>
    exact preserved index values next stable _ checked
  | adr page rd offset =>
    cases page with
    | false => exact adr index after rd offset target values next stable checked
    | true => exact ordinary index _ target values next stable checked
  | memory isLoad size rt rn address =>
    cases address with
    | offset offset =>
      cases isLoad with
      | true => exact load index after size rt rn offset target values next stable checked
      | false => exact store index after size rt rn offset target values next stable checked
    | _ => exact ordinary index _ target values next stable checked
  | _ => exact ordinary index _ target values next stable checked

#print axioms ordinary
#print axioms reset
#print axioms step
end SClean.StepStability
