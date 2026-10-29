import STune.Split.Safety.Projection

/-! [observed] Ordinary addresses and Boolean branches in both literal images
never consume LR. Saved-link payloads are handled separately. [inferred] This
small independent literal check justifies excluding x30 from scalar demand.
-- @ref LLP 0002.003#34-producers — exclude mapped code pointers from ordinary data operands.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

namespace Operands

def privateCheck (size : Size) (register base : Reg) (mode : Address) : Bool :=
  if size = .x ∧ base = 6 then match mode with
    | .offset offset => decide (offset.toNat%8 = 0 ∧ offset.toNat+8 ≤ 25904) &&
      (if register.toNat = 30 then decide (offset.toNat ∈ SClean.Links.proposal.links)
       else decide (offset.toNat ∉ SClean.Links.proposal.links))
    | _ => true
  else true

def linkCheck (size : Size) (register base : Reg) (mode : Address) : Bool :=
  if register.toNat = 30 then decide (size = .x ∧ base = 6) &&
    (match mode with | .offset _ => true | _ => false)
  else true

def check (instruction : Instr) : Bool :=
  match instruction with
  | .memory _ size register base mode => decide (base.toNat ≠ 30) &&
      (SPromote.Static.addressInputs mode).all (fun q => decide (q ≠ 30)) && privateCheck size register base mode
      && linkCheck size register base mode
  | .compareBranch _ _ register _ | .testBranch _ register _ _ => decide (register.toNat ≠ 30)
  | _ => true

theorem clean : SClean.cleanImage.intentions.all check = true := by decide +kernel

theorem tuned : tunedImage.intentions.all check = true := by decide +kernel

theorem private_bounds (load : Bool) (register : Reg) (offset : Addr)
    (checked : check (.memory load .x register 6 (.offset offset)) = true) :
    offset.toNat%8 = 0 ∧ offset.toNat+8 ≤ 25904 := by
  have slotFacts := (Bool.and_eq_true_iff.mp (Bool.and_eq_true_iff.mp checked).1).2
  simp only [privateCheck,and_self,↓reduceIte,Bool.and_eq_true,decide_eq_true_eq] at slotFacts
  exact slotFacts.1

theorem private_nonlink (load : Bool) (register : Reg) (offset : Addr) (ordinary : register.toNat ≠ 30)
    (checked : check (.memory load .x register 6 (.offset offset)) = true) :
    offset.toNat ∉ SClean.Links.proposal.links := by
  have slotFacts := (Bool.and_eq_true_iff.mp (Bool.and_eq_true_iff.mp checked).1).2
  simp only [privateCheck,and_self,↓reduceIte,ordinary,Bool.and_eq_true,decide_eq_true_eq] at slotFacts
  exact slotFacts.2

theorem source (index : Nat) (bound : index < 8985) (instruction : Instr)
    (actual : Local.sourceOption index = some instruction) : check instruction = true := by
  obtain ⟨_kept,same⟩ := source_candidate index instruction actual
  have within : SClean.Position.point index < SClean.cleanImage.intentions.length := by
    rw [SClean.DecodeFacts.instruction_count]
    exact clean_index_bound index bound
  have lookup := Lookup.source _ (clean_index_bound index bound)
  rw [List.getElem?_eq_getElem within,Option.getD_some,same] at lookup
  exact List.all_eq_true.mp clean instruction (lookup ▸ List.getElem_mem within)

theorem target (index : Nat) (bound : index < 8985) (instruction : Instr)
    (actual : Local.targetOption index = some instruction) : check instruction = true := by
  obtain ⟨_clean,kept,same⟩ := target_candidate index instruction actual
  have lookup := Lookup.target _ (Sound.target_bound _ (clean_index_bound index bound) kept)
  rw [same] at lookup
  exact List.all_eq_true.mp tuned instruction (List.mem_of_getElem? lookup)

end Operands
end STune.Split.Safety
