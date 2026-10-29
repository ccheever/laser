import SClean.MachineMemory
import SClean.ValueInterpretation

/-!
[inferred] Fresh source placement preserves all actual initial scalar and
private-word values. No uninitialized frame read is asserted safe here; these
are mathematical views of caller memory used to initialize live value names.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — initialize the concrete two-sided value relation for arbitrary admitted clean callers.
-/
namespace SClean.InitialValues
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem frame_bytes (a : EntryInput) (base : Nat) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory) (space : ReferenceEntry.Space a base target) :
    ∀ offset, offset < 25904 → (ReferenceEntry.state a base target).machine.mem (a.frames+BitVec.ofNat 64 offset) = target.machine.mem (a.frames+BitVec.ofNat 64 offset) := by
  intro offset bound
  let region := privateFrameRegion lexerS3 a
  have member : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 a := by simp [region,SPromote.ShiftedRegions.fixedRegions]
  have entryMember : region ∈ entryRegions lexerS3 a := ReferenceContract.fixed_member a region member
  have nowrap := (contract.2.2.2.2.2.2.1 region entryMember).1
  have inside := RegionMemory.region_range region a.frames 25904 nowrap (Nat.le_refl _) (Nat.le_refl _) offset bound
  exact ReferenceEntry.preserve a base target space region member _ inside

theorem view (a : EntryInput) (base : Nat) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory) (space : ReferenceEntry.Space a base target) (q : Nat) :
    Interpretation.view a.frames (ReferenceEntry.state a base target).machine q = Interpretation.view a.frames target.machine q := by
  by_cases stack : q = 33
  · subst q
    rfl
  · simp only [Interpretation.view,stack,↓reduceIte]
    unfold SPromote.WordView.view
    split
    · rfl
    · split
      · rfl
      · split
        · rename_i slot
          apply Lower.readLE_congr
          intro i bound
          have bytes := frame_bytes a base memory target contract space (q-100000+i) (by omega)
          simpa only [BitVec.ofNat_add,BitVec.add_assoc] using bytes
        · rfl

theorem interpreted (a : EntryInput) (base : Nat) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory) (space : ReferenceEntry.Space a base target) (live : List Nat) :
    let source := (ReferenceEntry.state a base target).machine
    let environment := ValueInterpretation.initialEnvironment a.frames
      (BitVec.ofNat 64 base+BitVec.ofNat 64 35940) (a.imageBase+BitVec.ofNat 64 24108) source target.machine
    Represents (fun _ => True) (Symbolic.initial live).source environment a.frames source ∧
      Represents (fun _ => True) (Symbolic.initial live).target environment a.frames target.machine := by
  exact ValueInterpretation.initial a.frames _ _ _ _ live (fun q _ _ => view a base memory target contract space q) rfl

#print axioms interpreted
end SClean.InitialValues
