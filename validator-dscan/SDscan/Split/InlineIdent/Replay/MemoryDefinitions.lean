import SDscan.Split.InlineIdent.Replay.Hardware
import SShape.Split.Control.MemoryOps

/-! [inferred] A plain scalar memory instruction defines only its loaded GP destination.
-- @ref LLP 0002.003#34-producers — discard promoted abstract home keys only after proving their range.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def replayStaticSlots (size : Arm64.Size) (rn : Reg) (mode : Address) : List Nat :=
  match size,rn.toNat,mode with
  | .x,6,.offset off => if SPromote.Static.plan (100000+off.toNat) ≠ 100000+off.toNat then [100000+off.toNat] else []
  | _,_,_ => []

theorem replay_static_slots_large (size : Arm64.Size) (rn : Reg) (mode : Address) :
    ∀ key ∈ replayStaticSlots size rn mode, 100000 ≤ key := by
  unfold replayStaticSlots
  split
  · split
    · intro key member; have same := List.mem_singleton.mp member; omega
    · intros; contradiction
  · intros; contradiction

theorem replay_memory_definitions (load : Bool) (size : Arm64.Size) (rt rn : Fin 31) (mode : Address)
    (uses definitions : List Nat)
    (raw : SShape.Split.Values.hardwareEffects (.memory load size (Recipe.reg rt) (Recipe.reg rn) mode) = some (uses,definitions)) :
    ∀ key ∈ definitions, load = true ∧ key = rt.val := by
  let slots := replayStaticSlots size (Recipe.reg rn) mode
  let summary : SPromote.Static.Effects := SPromote.Static.normalize
    ⟨(SPromote.Static.register (Recipe.reg rn)++SPromote.Static.addressInputs mode++
       if load then [] else SPromote.Static.register (Recipe.reg rt))++if load then slots else [],
      (if load then SPromote.Static.destination (Recipe.reg rt) else [])++if load then [] else slots⟩
  have shape : SPromote.Static.effects (.memory load size (Recipe.reg rt) (Recipe.reg rn) mode) = some summary := by rfl
  have form : some (summary.uses.filter (· < 34),summary.definitions.filter (· < 34)) = some (uses,definitions) := by
    simpa only [SShape.Split.Values.hardwareEffects,STune.Checker.effects,shape,Bind.bind,Option.bind_some,Pure.pure] using raw
  have definitionEq : summary.definitions.filter (· < 34) = definitions := congrArg Prod.snd (Option.some.inj form)
  intro key member
  rw [←definitionEq] at member
  obtain ⟨member,small⟩ := List.mem_filter.mp member
  have actual : key ∈ (if load then SPromote.Static.destination (Recipe.reg rt) else [])++if load then [] else slots :=
    (SPromote.SummarySound.mem_normalize_definitions _ _).mp member
  have smallN : key < 34 := of_decide_eq_true small
  cases load with
  | false =>
    simp only [Bool.false_eq_true,ite_false,List.nil_append] at actual
    have large := replay_static_slots_large size (Recipe.reg rn) mode key actual
    omega
  | true =>
    simp only [ite_true,List.append_nil,SPromote.Static.destination,Bool.false_eq_true,ite_false,
      SPromote.Static.register,Recipe.reg_toNat,rt.isLt,↓reduceIte,List.append_nil,List.mem_singleton] at actual
    exact ⟨rfl,actual⟩

#print axioms replay_memory_definitions
end SDscan.Split.InlineIdent
