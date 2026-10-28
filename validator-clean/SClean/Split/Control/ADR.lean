import SClean.Split.Control.RowControl
import SClean.Split.Control.Sequential
import SClean.Split.Control.OperandShape
import SClean.JointADR

/-!
[inferred] ADR creates the two distinct canonical pool names at their actual
PC-relative addresses. Its destination is outside the link-origin domain.
-- @ref LLP 0002.003#34-producers — interpret relocated pool creation while retaining control and saved-link facts.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem adr_parts (index : Nat) (after : List Nat) (register : Arm64.Reg) (offset : Addr)
    (target : Option Arm64.Instr) (values result : Symbolic.Pair)
    (checked : Symbolic.step index after (.adr false register offset) target values = some result) :
    ∃ targetOffset,
      (BitVec.ofNat 64 (4*index)+offset).toNat = 35940 ∧ register.toNat < 31 ∧
      target = some (.adr false register targetOffset) ∧
      (BitVec.ofNat 64 (4*Position.point index)+targetOffset).toNat = 24108 ∧
      result = ⟨Symbolic.update values.source register.toNat (Symbolic.atom 3 0 0),
        Symbolic.update values.target register.toNat (Symbolic.atom 4 0 0)⟩ := by
  dsimp only [Symbolic.step] at checked
  split at checked
  · rename_i sourceGood
    split at checked
    · rename_i _target targetRegister targetOffset
      split at checked
      · rename_i targetGood
        have same : targetRegister = register := targetGood.1
        subst targetRegister
        exact ⟨targetOffset,sourceGood.1,sourceGood.2,rfl,targetGood.2,(Option.some.inj checked).symm⟩
      · contradiction
    · contradiction
  · contradiction

theorem adr_origin (origins : Nat → Addr) (frame : Addr) (facts : Links.Facts) (state : Arm64.State)
    (register : Fin 31) (offset : Addr) (ordinary : register.val ≠ 30)
    (names : facts.known.all (fun pair => SPromote.OriginShape.allowed pair.1) = true)
    (holds : LinksSound.Holds origins frame facts state) :
    LinksSound.Holds origins frame facts (Arm64.exec (.adr false (Recipe.reg register) offset) state) := by
  unfold LinksSound.Holds SPromote.Links.Holds SPromote.Links.view at holds ⊢
  change SPromote.LinksSound.Describes origins (fun q => SPromote.Abstract.lookup q facts.known)
    (SPromote.WordView.view 3238 frame {state.writeX (Recipe.reg register) (state.pc+offset) false with pc := state.pc+4})
  rw [SPromote.WordView.pc,SPromote.WordView.write_register]
  exact SPromote.OriginMachine.write_preserves origins (fun q => SPromote.Abstract.lookup q facts.known) _ register.val _
    (SPromote.OriginMachine.unprotected_absent facts names register.val (SPromote.PrivateOrigins.physical_unprotected register ordinary)) holds

theorem row_adr (run : Run) (cursor : Cursor) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (invariant : RowInvariant run cursor sources target)
    (result : Symbolic.Pair) (register : Arm64.Reg) (offset : Addr)
    (source : Position.source cursor.index = .adr false register offset)
    (checked : Symbolic.step cursor.index cursor.row.out (Position.source cursor.index) (selected cursor.index)
      (Tables.interpret cursor.before) = some result) :
    RawResult run cursor sources target result := by
  have typed := checked
  rw [source] at typed
  obtain ⟨targetOffset,sourcePool,physical,selectedEq,targetPool,resultEq⟩ :=
    adr_parts cursor.index cursor.row.out register offset (selected cursor.index) _ result typed
  let destination : Fin 31 := ⟨register.toNat,physical⟩
  have registerEq : Recipe.reg destination = register := by apply BitVec.eq_of_toNat_eq; rw [Recipe.reg_toNat]
  have ordinary : destination.val ≠ 30 := adr_data_register cursor.index cursor.bounds.2.2 false register offset source
  have sourceValid := cursor.source_valid
  rw [source,←registerEq] at sourceValid
  have targetDemand := cursor.target_checked
  rw [selectedEq,←registerEq] at targetDemand
  obtain ⟨effect,targetEffects⟩ := TargetEffects.checked cursor.row cursor.nextDemand cursor.targetRow _ targetDemand
  subst result
  refine ⟨?_,?_,?_,?_⟩
  · apply heap_no_stores run cursor sources target invariant.heap invariant.pcs
    · rw [source]
      intro state
      rfl
    · rw [selectedEq]
      intro candidate member state
      cases List.mem_singleton.mp member
      rfl
  · intro placement
    obtain ⟨environment,related,bases⟩ := invariant.meaning placement
    have left : BitVec.ofNat 64 placement.val+BitVec.ofNat 64 35940 = (sources placement).machine.pc+offset := by
      exact (RegisterControl.pool_pointer (sources placement).machine _ cursor.index 35940 offset (invariant.pcs.1 placement) sourcePool).symm
    have right : run.a.imageBase+BitVec.ofNat 64 24108 = target.machine.pc+targetOffset := by
      exact (RegisterControl.pool_pointer target.machine _ (Position.point cursor.index) 24108 targetOffset invariant.pcs.2 targetPool).symm
    have meaning := JointADR.interpret cursor.row (TargetEffects.row cursor.row cursor.targetRow effect) (Tables.interpret cursor.before)
      environment run.a.frames _ _ (sources placement).machine target.machine related bases destination offset targetOffset
      sourceValid.checked targetEffects left right
    refine ⟨environment,?_,bases⟩
    simpa only [TargetEffects.row,nextSources,nextTarget,source,selectedEq,optional,Word.exec,registerEq,Recipe.reg_toNat] using meaning
  · rw [nextSources_instruction cursor sources _ source]
    dsimp only [nextTarget]
    rw [source,selectedEq,←registerEq]
    have names := ClassifiedOrigins.names _ cursor.row cursor.links
    refine ⟨?_,?_⟩
    · intro placement q tag known
      exact adr_origin _ run.a.frames _ (sources placement).machine destination offset ordinary names
        (invariant.origins.source placement) q tag known
    · intro q tag known
      exact adr_origin _ run.a.frames _ target.machine destination targetOffset ordinary names invariant.origins.target q tag known
  · left
    have targetSequential : ∀ candidate ∈ (selected cursor.index).toList, Recipe.sequential candidate = true := by
      rw [selectedEq]
      intro candidate member
      cases List.mem_singleton.mp member
      rfl
    exact sequential_route run sources target cursor.row cursor.index cursor.bounds.2.2 invariant.pcs cursor.coordinates.2
      (Position.source cursor.index) rfl cursor.source_valid (by rw [source]; rfl) targetSequential

#print axioms row_adr
end SClean.Split.Control
