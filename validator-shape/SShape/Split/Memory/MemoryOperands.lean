import SShape.Split.Memory.Machine

-- @ref LLP 0002.003#34-producers — equal demanded physical operands give actual equal addresses and store payloads.
namespace SShape.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem memory_target_form (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (form : Demand.sourceForm (.memory load size rt rn mode) = true) (ordinary : rt.toNat ≠ 30) :
    STune.Split.Memory.Metadata.targetForm (.memory load size rt rn mode) = true := by
  unfold Demand.sourceForm at form
  split at form <;> simp_all

theorem memory_raw (i : Nat) (bound : i < 4419) (outside : Demand.interior i = false) (normal : Demand.special i = false)
    (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (shape : Certificate.source i = .memory load size rt rn mode) :
    ∃ summary : SPromote.Static.Effects, SPromote.Static.effects (.memory load size rt rn mode) = some summary ∧
      (∀ q, q < 34 → q ≠ 30 → (q ∈ (Demand.row i).uses ↔ q ∈ summary.uses)) ∧
      (∀ q, q < 34 → q ≠ 30 → (q ∈ (Demand.row i).defs ↔ q ∈ summary.definitions)) := by
  have checked := Demand.ordinary_effects i bound outside normal
  rw [shape] at checked
  change (STune.Checker.effects (.memory load size rt rn mode)).map
    (fun (u,d) => (u.filter (· != 30),d.filter (· != 30))) = some _ at checked
  obtain ⟨summary,raw,uses,defs⟩ := raw_map _ _ _ checked
  refine ⟨summary,raw,?_,?_⟩
  · intro q small notLink
    rw [uses]
    simp [small,notLink]
  · intro q small notLink
    rw [defs]
    simp [small,notLink]

theorem memory_uses (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (summary : SPromote.Static.Effects) (raw : SPromote.Static.effects (.memory load size rt rn mode) = some summary) :
    (∀ q ∈ SPromote.Static.register rn, q ∈ summary.uses) ∧
    (∀ q ∈ SPromote.Static.addressInputs mode, q ∈ summary.uses) ∧
    (load = false → ∀ q ∈ SPromote.Static.register rt, q ∈ summary.uses) := by
  simp only [SPromote.Static.effects,Bind.bind,Option.bind,Pure.pure,Option.some.injEq] at raw
  rw [←raw]
  simp only [SPromote.SummarySound.mem_normalize_uses,List.mem_append]
  exact ⟨fun q member => Or.inl (Or.inl (Or.inl member)),
    fun q member => Or.inl (Or.inl (Or.inr member)),
    fun eq q member => Or.inl (Or.inr (by simpa only [eq,Bool.false_eq_true,↓reduceIte] using member))⟩

theorem memory_read (i : Nat) (bound : i < 4419) (source target : Arm64.State) (shared : Shared i source target)
    (summary : SPromote.Static.Effects)
    (uses : ∀ q, q < 34 → q ≠ 30 → (q ∈ (Demand.row i).uses ↔ q ∈ summary.uses))
    (r : Reg) (physical : r.toNat < 31) (ordinary : r.toNat ≠ 30)
    (included : ∀ q ∈ SPromote.Static.register r, q ∈ summary.uses) :
    source.readX r = target.readX r := by
  have member := included r.toNat (by simp [SPromote.Static.register,physical])
  have same := shared.1 ⟨r.toNat,physical⟩
    (Demand.uses_live i bound r.toNat ((uses r.toNat (by omega) ordinary).mpr member))
  simpa only [Arm64.State.readX,physical,↓reduceDIte] using same

theorem memory_address (i : Nat) (bound : i < 4419) (outside : Demand.interior i = false) (normal : Demand.special i = false)
    (source target : Arm64.State) (shared : Shared i source target)
    (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (shape : Certificate.source i = .memory load size rt rn mode) (notLink : rt.toNat ≠ 30) :
    (Arm64.address source rn mode).1 = (Arm64.address target rn mode).1 ∧
    (load = false → source.readX rt = target.readX rt) := by
  have form := (Demand.ordinary i bound outside normal).1
  rw [shape] at form
  have form := memory_target_form load size rt rn mode form notLink
  obtain ⟨_,rtBound,rtOrdinary,rnBound,rnOrdinary,plain,indexOrdinary⟩ :=
    STune.Split.Memory.MetadataSound.target_memory load size rt rn mode form
  obtain ⟨summary,raw,uses,defs⟩ := memory_raw i bound outside normal load size rt rn mode shape
  obtain ⟨baseUses,indexUses,storeUses⟩ := memory_uses load size rt rn mode summary raw
  have base := memory_read i bound source target shared summary uses rn rnBound rnOrdinary baseUses
  have baseTrue : source.readX rn true = target.readX rn true := by
    simpa only [Arm64.State.readX,rnBound,↓reduceDIte] using base
  constructor
  · cases mode with
    | offset offset => simp only [Arm64.address,baseTrue]
    | pre offset | post offset => contradiction
    | reg r extension amount =>
      have index : source.readX r = target.readX r := by
        by_cases valid : r.toNat < 31
        · exact memory_read i bound source target shared summary uses r valid (indexOrdinary r extension amount rfl) indexUses
        · simp [Arm64.State.readX,valid]
      simp only [Arm64.address,baseTrue,index]
  · intro stored
    exact memory_read i bound source target shared summary uses rt rtBound rtOrdinary (storeUses stored)

end SShape.Split.Memory
