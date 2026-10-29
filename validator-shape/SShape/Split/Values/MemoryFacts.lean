import SShape.Split.Values.PinsFacts
import SShape.Split.Values.Machine

-- @ref LLP 0002.003#34-producers — derive equality of actual memory addresses and ordinary store operands from checked live inputs.
namespace SShape.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] demands Certificate.proposal Certificate.source

theorem register_input (run : SShape.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (bound : index < 4419) (equal : LiveEq (ordinaryLive index) source.machine target.machine)
    (r : Reg) (physical : r.toNat < 31) (ordinary : r.toNat ≠ 30) (used : r.toNat ∈ (demand index).uses) :
    source.machine.readX r = target.machine.readX r := by
  have member : r.toNat ∈ ordinaryLive index := List.mem_filter.mpr
    ⟨(site_facts index bound).uses r.toNat used,bne_iff_ne.mpr ordinary⟩
  simpa only [State.readX,physical,↓reduceDIte] using equal.register ⟨r.toNat,physical⟩ member

theorem memory_operands (run : SShape.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (bound : index < 4419) (equal : LiveEq (ordinaryLive index) source.machine target.machine)
    (load : Bool) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (actual : Certificate.source index = .memory load size rt rn mode) :
    (Arm64.address source.machine rn mode).1 = (Arm64.address target.machine rn mode).1 ∧
    (load = false → rt ≠ 30 → source.machine.readX rt = target.machine.readX rt) := by
  have pins := memory_pins index bound
  rw [actual] at pins
  simp only [memoryPins,Bool.and_eq_true,decide_eq_true_eq] at pins
  obtain ⟨⟨physical,used⟩,indexPhysical⟩ := pins
  have uses (r : Nat) (member : r ∈ SPromote.Static.register rn ++ SPromote.Static.addressInputs mode ++
      (if load then [] else SPromote.Static.register rt)) : r ∈ (demand index).uses :=
    List.contains_iff_mem.mp (List.all_eq_true.mp used r member)
  have form := (site_facts index bound).form
  rw [actual] at form
  have parts := STune.Split.Values.memory_form load size rt rn mode form
  have base := register_input run index source target bound equal rn physical.2 parts.2.2.1
    (uses rn.toNat (by simp [SPromote.Static.register,physical.2]))
  have baseStack : source.machine.readX rn true = target.machine.readX rn true := by
    simpa only [State.readX,physical.2,↓reduceDIte] using base
  refine ⟨?_,?_⟩
  · rcases parts.2.1 with ⟨offset,offsetMode | ⟨r,ext,amount,registerMode⟩⟩
    · subst mode
      simp only [Arm64.address,baseStack]
    · subst mode
      have small : r.toNat < 31 := of_decide_eq_true indexPhysical
      have nonlink := parts.2.2.2 r ext amount rfl
      have read := register_input run index source target bound equal r small nonlink
        (uses r.toNat (by simp [SPromote.Static.addressInputs,SPromote.Static.register,small]))
      simp only [Arm64.address,baseStack,read]
  · intro store ordinary
    have nonlink : rt.toNat ≠ 30 := by
      intro same
      exact ordinary (BitVec.eq_of_toNat_eq same)
    exact register_input run index source target bound equal rt physical.1 nonlink
      (uses rt.toNat (by simp [store,SPromote.Static.register,physical.1]))

end SShape.Split.Values
