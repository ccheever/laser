import STune.Split.Values.Fields

/-!
[inferred] Retained ADRs name the shared pool coordinates. Deleted ADRs retain
a distinct fixed interpretation, so their dead source values remain sound.
-- @ref LLP 0002.003#34-producers — interpret actual PC-relative values under the shrinking map.
-/
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Certificate.source Certificate.point

theorem adr_link_frame (state : Arm64.State) (register : Reg) (offset : Addr) (ordinary : register ≠ 30) :
    (Arm64.exec (.adr false register offset) state).x 30 = state.x 30 := by
  change (state.writeX register (state.pc+offset)).x 30 = state.x 30
  have other : (30 : Fin 31).val ≠ register.toNat := by
    intro same
    exact ordinary (BitVec.eq_of_toNat_eq same.symm)
  by_cases physical : register.toNat < 31
  · simp [Arm64.State.writeX,physical,other]
  · simp [Arm64.State.writeX,physical]

def poolTerm (index : Nat) (offset : Addr) : Term :=
  Symbolic.norm (.add .x64 false false) (Replay.atom 3 0 0)
    (.literal (BitVec.ofNat 64 (BitVec.ofNat 64 (4*index)+offset).toNat))

theorem poolTerm_eval (environment : Environment) (base : Addr) (based : Based environment base)
    (index : Nat) (offset : Addr) :
    (poolTerm index offset).eval environment = base+(BitVec.ofNat 64 (4*index)+offset) := by
  simp only [poolTerm,Symbolic.norm,Term.normalize_eval,apply_eval,Replay.atom,Term.eval,
    zero,SClean.PoolValues.add,BitVec.ofNat_toNat,BitVec.setWidth_eq]
  rw [based]

theorem retained_adr (run : STune.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (values : Symbolic.Pair)
    (meaning : Meaning run.a.imageBase values source.machine target.machine)
    (rd dest : Reg) (leftOffset rightOffset : Addr) (leftOrdinary : rd ≠ 30) (rightOrdinary : dest ≠ 30)
    (pool : ¬ (BitVec.ofNat 64 (4*index)+leftOffset).toNat < 24108)
    (offset : rightOffset = Certificate.displacement index leftOffset) :
    Meaning run.a.imageBase
      ⟨Replay.update values.source rd.toNat (poolTerm index leftOffset),
        Replay.update values.target dest.toNat (poolTerm index leftOffset)⟩
      (Word.exec (.adr false rd leftOffset) source).machine (Word.exec (.adr false dest rightOffset) target).machine ∧
    DataAfter run (Word.exec (.adr false rd leftOffset) source) (Word.exec (.adr false dest rightOffset) target) := by
  obtain ⟨environment,based,adrs,left,right⟩ := meaning
  have sourceValue : (poolTerm index leftOffset).eval environment = source.machine.pc+leftOffset := by
    rw [poolTerm_eval environment run.a.imageBase based,pair.sourcePC]
    bv_omega
  have targetValue : (poolTerm index leftOffset).eval environment = target.machine.pc+rightOffset := by
    rw [poolTerm_eval environment run.a.imageBase based,pair.targetPC,offset,Sound.relative]
    unfold Certificate.bytePoint
    rw [if_neg pool,BitVec.ofNat_toNat,BitVec.setWidth_eq]
  refine ⟨⟨environment,based,adrs,
    adr_holds values.source environment source.machine left rd leftOffset _ sourceValue,
    adr_holds values.target environment target.machine right dest rightOffset _ targetValue⟩,?_⟩
  apply frame_fields run index source target _ _ pair (no_store_frame _ source rfl) (no_store_frame _ target rfl)
  change Links.Tagged run.a.imageBase (run.target.machine.x 30)
    ((Arm64.exec (.adr false rd leftOffset) source.machine).x 30)
    ((Arm64.exec (.adr false dest rightOffset) target.machine).x 30)
  rw [adr_link_frame source.machine rd leftOffset leftOrdinary,adr_link_frame target.machine dest rightOffset rightOrdinary]
  exact pair.link

theorem deleted_adr (run : STune.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (values : Symbolic.Pair)
    (meaning : Meaning run.a.imageBase values source.machine target.machine) (rd : Reg) (offset : Addr)
    (ordinary : rd ≠ 30) (actual : Certificate.source index = .adr false rd offset) :
    Meaning run.a.imageBase ⟨Replay.update values.source rd.toNat (Replay.atom 4 index 0),values.target⟩
      (Word.exec (.adr false rd offset) source).machine target.machine ∧
    DataAfter run (Word.exec (.adr false rd offset) source) target := by
  obtain ⟨environment,based,adrs,left,right⟩ := meaning
  have value := adrs index
  simp only [adrAt,actual] at value
  have actualValue : (Replay.atom 4 index 0).eval environment = source.machine.pc+offset := by
    change environment ⟨4,index,0⟩ = _
    rw [value,pair.sourcePC]
  refine ⟨⟨environment,based,adrs,adr_holds values.source environment source.machine left rd offset _ actualValue,right⟩,?_⟩
  apply frame_fields run index source target _ target pair (no_store_frame _ source rfl) (fun _ => ⟨rfl,rfl⟩)
  change Links.Tagged run.a.imageBase (run.target.machine.x 30)
    ((Arm64.exec (.adr false rd offset) source.machine).x 30) (target.machine.x 30)
  rw [adr_link_frame source.machine rd offset ordinary]
  exact pair.link

#print axioms retained_adr
#print axioms deleted_adr
end STune.Split.Values
