import SDscan.Split.HelperIdent.CopyResources
import SDscan.Split.HelperIdent.AtSourceResources

/-! [inferred] Source safety witnesses every caller reload's incoming
initialization when the block does not overwrite that loaded cell.
-- @ref LLP 0002.003#34-producers — recover caller inputs from actual safe prefixes.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine SPromote.CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

def copyPullback (operations : List (Copy 3238)) : Bool :=
  (copyLoads operations).all fun offset => (operations.map Copy.instruction).all (slotKeeps offset)

theorem source_copy_inputs (run : Run 0) (s : FragmentV1Machine.State) (operations : List (Copy 3238))
    (base : s.machine.x 6 = run.a.frames)
    (keepsBase : (operations.map Copy.instruction).all (SClean.RegisterPath.keeps 6) = true)
    (checked : copyPullback operations = true)
    (located : Word.Located SShape.shapedImage (operations.map Copy.instruction) s)
    (safe : Word.Safe (operations.map Copy.instruction) s) :
    ∀ offset ∈ copyLoads operations, SlotInitialized s (run.a.frames+BitVec.ofNat 64 offset) := by
  intro offset member
  obtain ⟨op,found,equal⟩ := List.mem_filterMap.mp member
  cases op with
  | store input slot => contradiction
  | move output input => contradiction
  | load output slot =>
    have same : 8*slot.val = offset := Option.some.inj equal
    obtain ⟨lead,rest,split⟩ := List.mem_iff_append.mp found
    have leadBase : (lead.map Copy.instruction).all (SClean.RegisterPath.keeps 6) = true := by
      rw [split,List.map_append,List.all_append] at keepsBase
      simp only [Bool.and_eq_true] at keepsBase
      exact keepsBase.1
    have leadSlot : (lead.map Copy.instruction).all (slotKeeps offset) = true := by
      have full := List.all_eq_true.mp checked offset member
      rw [split,List.map_append,List.all_append] at full
      simp only [Bool.and_eq_true] at full
      exact full.1
    have leadLocated : Word.Located SShape.shapedImage (lead.map Copy.instruction) s := by
      rw [split,List.map_append,Word.located_append] at located
      exact located.1
    have loaded := safe_load_home run s (lead.map Copy.instruction) (rest.map Copy.instruction)
      offset (Recipe.reg output) base (by rw [←same]; omega) (by rw [←same]; have := slot.isLt; omega)
      leadBase leadSlot (source_reserved _ s leadLocated)
    apply loaded
    rw [split,List.map_append,List.map_cons] at safe
    simpa only [Copy.instruction,←same] using safe

 theorem target_copy_safe (run : Run 0) (source target : FragmentV1Machine.State) (operations : List (Copy 3238))
    (sourceBase : source.machine.x 6 = run.a.frames) (targetBase : target.machine.x 6 = run.a.frames)
    (region : Recipe.frameRegion lexerS3 run.a ∈ target.entry.regions)
    (baseSafe : ∀ op ∈ operations, op.baseSafe)
    (keepsBase : (operations.map Copy.instruction).all (SClean.RegisterPath.keeps 6) = true)
    (checked : copyPullback operations = true)
    (located : Word.Located SShape.shapedImage (operations.map Copy.instruction) source)
    (safe : Word.Safe (operations.map Copy.instruction) source)
    (ghosts : ∀ offset ∈ copyLoads operations, ∀ j, j < 8 →
      source.initialized (run.a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 j) =
      target.initialized (run.a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 j)) :
    Word.Safe (operations.map Copy.instruction) target := by
  apply SPromote.CopySafety.execute_safe lexerS3 run.a target operations targetBase region run.entry.frameNoWrap (by decide) baseSafe
  apply copies_need run.a target operations
  have initialized := source_copy_inputs run source operations sourceBase keepsBase checked located safe
  intro offset member j bound
  rw [←ghosts offset member j bound]
  exact initialized offset member j bound

#print axioms target_copy_safe
end SDscan.Split.HelperIdent.Contextual
