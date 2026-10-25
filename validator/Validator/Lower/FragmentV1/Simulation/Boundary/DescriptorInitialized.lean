import Validator.Lower.FragmentV1.Simulation.Boundary.DescriptorValues

/-!
[inferred] Initialization follows actual full-slot stores and is monotone
through the remaining prologue. No private initialized byte is assumed.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — initialize every derived descriptor component by encoded ingress.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option Elab.async false

theorem initialized_after (s : FragmentV1Machine.State) (addr : Addr)
    (h : SlotInitialized s addr) (code : List Arm64.Instr) : SlotInitialized (Word.execute code s) addr := by
  intro j hj
  exact Word.execute_initialized code s _ (h j hj)

def DerivedInitialized {ctx : Certificate.Context} (homes : EntryHomes ctx) (a : EntryInput)
    (s : FragmentV1Machine.State) : Prop :=
  SlotInitialized s (a.frames+BitVec.ofNat 64 (ctx.frame.offset+homes.source.lengthOffset)) ∧
  SlotInitialized s (a.frames+BitVec.ofNat 64 (ctx.frame.offset+homes.tokens.lengthOffset)) ∧
  SlotInitialized s (a.frames+BitVec.ofNat 64 (ctx.frame.offset+homes.refusals.lengthOffset)) ∧
  SlotInitialized s (a.frames+BitVec.ofNat 64 (ctx.frame.offset+homes.levels.lengthOffset)) ∧
  SlotInitialized s (a.frames+BitVec.ofNat 64 (ctx.frame.offset+homes.saved.lengthOffset)) ∧
  SlotInitialized s (a.frames+BitVec.ofNat 64 (ctx.frame.offset+homes.saved.baseOffset))

attribute [local irreducible] preparationCode Word.execute Lower.execList SlotInitialized

theorem preparation_derived_initialized (p : Program) (candidate : AllocationCandidate) (image : Image)
    (entry : EntrySyntax p candidate image) (a : EntryInput) (raw : Arm64.State)
    (hb : raw.x 6 = a.frames) :
    DerivedInitialized entry.homes a (Word.execute (preparationCode entry.homes) (lift p a raw)) := by
  let initial := lift p a raw
  let cap := capture (rawSaveSlots entry.homes.arguments (entry.ctx.frame.offset+entry.ctx.frame.savedLink))
  let before := DescriptorInit.code entry.homes.beforeLevels
  let constant := compactConstant 0 (BitVec.ofNat 64 entry.ctx.program.entry.levelCount)
  let level := capture entry.homes.levelSlots
  let saved := entry.homes.savedBase.code
  let tail := compactConstant 0 0 ++ capture (zeroSlots entry.ctx.fn entry.ctx.frame) ++
    reload (reloadHomeSlots entry.ctx.frame entry.homes.logicalLength ++ reloadHomeSlots entry.ctx.frame entry.homes.tokenCapacity)
  have hcode : preparationCode entry.homes = cap ++ before ++ constant ++ level ++ saved ++ tail := by
    simp only [preparationCode,EntryHomes.ingressCode,cap,before,constant,level,saved,tail,List.append_assoc]
  have hb1 : (Word.execute cap initial).machine.x 6 = a.frames := by
    rw [Word.execute_machine]
    exact (capture_other _ raw 6 (by decide)).trans hb
  have hb2 : (Word.execute (cap++before++constant) initial).machine.x 6 = a.frames := by
    simp only [Word.execute_append,Word.execute_machine,cap,before,constant,
      compactConstant_other _ 0 6 _ (by decide),DescriptorInit.code_base,capture_other _ _ 6 (by decide)]
    exact hb
  have hb3 : (Word.execute (cap++before++constant++level) initial).machine.x 6 = a.frames := by
    rw [Word.execute_append,Word.execute_machine]
    exact (capture_other _ _ 6 (by decide)).trans hb2
  have beforeInit (op : DescriptorInit.Op) (hm : op ∈ entry.homes.beforeLevels) :
      SlotInitialized (Word.execute (preparationCode entry.homes) initial) (a.frames+BitVec.ofNat 64 op.target) := by
    have init := DescriptorInit.initialized entry.homes.beforeLevels (Word.execute cap initial) op hm
    have hi : SlotInitialized (Word.execute before (Word.execute cap initial)) (a.frames+BitVec.ofNat 64 op.target) := by
      simpa only [hb1] using init
    have final := initialized_after _ _ hi (constant++level++saved++tail)
    simpa only [hcode,Word.execute_append,List.append_assoc] using final
  have levelInit (slot : RegisterSlot) (hm : slot ∈ entry.homes.levelSlots) :
      SlotInitialized (Word.execute (preparationCode entry.homes) initial) (a.frames+BitVec.ofNat 64 slot.2) := by
    have init := capture_initialized entry.homes.levelSlots (Word.execute (cap++before++constant) initial) slot hm
    have hi : SlotInitialized (Word.execute level (Word.execute (cap++before++constant) initial))
        (a.frames+BitVec.ofNat 64 slot.2) := by simpa only [hb2] using init
    have final := initialized_after _ _ hi (saved++tail)
    simpa only [hcode,Word.execute_append,List.append_assoc] using final
  have savedInit : SlotInitialized (Word.execute (preparationCode entry.homes) initial)
      (a.frames+BitVec.ofNat 64 entry.homes.savedBase.target) := by
    have init := entry.homes.savedBase.initialized (Word.execute (cap++before++constant++level) initial)
    have hi : SlotInitialized (Word.execute saved (Word.execute (cap++before++constant++level) initial))
        (a.frames+BitVec.ofNat 64 entry.homes.savedBase.target) := by simpa only [hb3] using init
    have final := initialized_after _ _ hi tail
    simpa only [hcode,Word.execute_append,List.append_assoc] using final
  refine ⟨?_,?_,?_,?_,?_,savedInit⟩
  · exact beforeInit (.add (entry.ctx.frame.offset+entry.homes.source.lengthOffset)
      (entry.ctx.frame.offset+entry.homes.logicalLength.offset) (BitVec.ofNat 64 entry.ctx.program.entry.paddingBytes)) (by simp [EntryHomes.beforeLevels])
  · exact beforeInit (.copy (entry.ctx.frame.offset+entry.homes.tokens.lengthOffset)
      (entry.ctx.frame.offset+entry.homes.tokenCapacity.offset)) (by simp [EntryHomes.beforeLevels])
  · exact beforeInit (.constant (entry.ctx.frame.offset+entry.homes.refusals.lengthOffset) 20) (by simp [EntryHomes.beforeLevels])
  · exact levelInit (0,entry.ctx.frame.offset+entry.homes.levels.lengthOffset) (by simp [EntryHomes.levelSlots])
  · exact levelInit (0,entry.ctx.frame.offset+entry.homes.saved.lengthOffset) (by simp [EntryHomes.levelSlots])

#print axioms preparation_derived_initialized
end Validator.Lower.FragmentV1.Simulation.Boundary
