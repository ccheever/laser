import SClean.Split.Vacuity

/-!
[inferred] A finite, actual empty-input run checks each row conclusion without
assuming any universal row. The path proposal is rechecked by the kernel.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — exercise the frozen interfaces on an inhabited complete caller.
-/
namespace SClean.Split.ExampleRun
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

private instance accessDecision (state : FragmentV1Machine.State) (event : Lower.Access) :
    Decidable (FragmentV1Machine.AccessAllowed state event) := by
  unfold FragmentV1Machine.AccessAllowed Region.NoWrap
  infer_instance

private instance classifiedDecision (frame code : Addr) (taken : List Nat) (event : Lower.Access) :
    Decidable (SPromote.AccessClass.Classified frame code taken event) := by
  unfold SPromote.AccessClass.Classified SPromote.Boundary.DataByte
  infer_instance

private instance primitiveDecision (frame code : Addr) (taken : List Nat) (instruction : Arm64.Instr)
    (state : FragmentV1Machine.State) : Decidable (SPromote.AccessClass.Primitive frame code taken instruction state) := by
  unfold SPromote.AccessClass.Primitive
  split <;> infer_instance

private def locatedCheck (image : Image) : List Arm64.Instr → FragmentV1Machine.State → Bool
  | [], _ => true
  | instruction::rest, state =>
    let index := sourceIndex state
    decide (index < image.intentions.length) && decide (image.intentions[index]? = some instruction) &&
      decide (state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*index)) &&
      locatedCheck image rest (Word.exec instruction state)

private theorem located_of_check (image : Image) (instructions : List Arm64.Instr)
    (state : FragmentV1Machine.State) (checked : locatedCheck image instructions state = true) :
    Word.Located image instructions state := by
  induction instructions generalizing state with
  | nil => trivial
  | cons instruction rest ih =>
    simp only [locatedCheck,Bool.and_eq_true,decide_eq_true_eq] at checked
    exact ⟨⟨sourceIndex state,checked.1.1.1,checked.1.1.2,checked.1.2⟩,ih _ checked.2⟩

private instance safeDecision : (instructions : List Arm64.Instr) →
    (state : FragmentV1Machine.State) → Decidable (Word.Safe instructions state)
  | [], _ => isTrue trivial
  | instruction::rest, state => by
    letI := safeDecision rest (Word.exec instruction state)
    unfold Word.Safe
    infer_instance

private instance scopeDecision (frame code : Addr) (taken : List Nat) :
    (instructions : List Arm64.Instr) → (state : FragmentV1Machine.State) →
    Decidable (SPromote.AccessClass.Path frame code taken instructions state)
  | [], _ => isTrue trivial
  | instruction::rest, state => by
    letI := scopeDecision frame code taken rest (Word.exec instruction state)
    unfold SPromote.AccessClass.Path
    infer_instance

private instance abiDecision (initial final : Arm64.State) : Decidable (ABIFrame initial final) := by
  unfold ABIFrame
  infer_instance

def indices : List Nat :=
  List.range 120 ++ (List.range 19).map (1405+·) ++
    (List.range 78).map (1498+·) ++ (List.range 22).map (1578+·)

def instructions : List Arm64.Instr := indices.map Position.source

theorem space : ReferenceEntry.Space Vacuity.input 2097152 Vacuity.target := by
  refine ⟨by decide +kernel,by decide +kernel,?_⟩
  have checked : (Fresh.forbidden Vacuity.input (Vacuity.target.machine.x 30)).all
      (fun region => decide (region.base.toNat+region.bytes ≤ 2097152)) = true := by decide +kernel
  intro region member
  exact Or.inr (of_decide_eq_true (List.all_eq_true.mp checked region member))

def run : Run := {
  a := Vacuity.input
  memory := Vacuity.target.machine.mem
  target := Vacuity.target
  base := 2097152
  observation := ⟨1,0,0,.tokens [⟨0,0,1,265⟩]⟩
  instructions := instructions
  contract := Vacuity.contract
  machine := Vacuity.machine
  entry := Vacuity.entry
  space := space
  located := located_of_check _ _ _ (by decide +kernel)
  safe := by decide +kernel
  scope := by decide +kernel
  returned := by decide +kernel
  observed := by decide +kernel
  abi := by decide +kernel }

theorem control : Word.Located cleanImage run.cleaned run.target ∧
    run.targetFinal.machine.pc = run.target.entry.machine.x 30 := by
  exact ⟨located_of_check _ _ _ (by decide +kernel),by decide +kernel⟩

theorem safety : Word.Safe run.cleaned run.target := by decide +kernel

theorem memory : OutputMemory run.a run.sourceFinal run.targetFinal := by
  unfold OutputMemory
  decide +kernel

theorem values :
    (∀ r : Fin 31, r.val ∈ [0,1,2] → run.sourceFinal.machine.x r = run.targetFinal.machine.x r) ∧
    (∀ r : Fin 31, 19 ≤ r.val → r.val < 29 → run.sourceFinal.machine.x r = run.targetFinal.machine.x r) ∧
    run.targetFinal.machine.x 30 = run.target.entry.machine.x 30 := by decide +kernel

#print axioms run
#print axioms control
#print axioms safety
#print axioms memory
#print axioms values
end SClean.Split.ExampleRun
