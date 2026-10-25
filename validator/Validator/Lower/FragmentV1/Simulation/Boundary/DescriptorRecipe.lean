import Validator.Lower.FragmentV1.Simulation.Boundary.EntryDescriptorBases

/-!
[inferred] The certificate materializes levelCount once for two stores,
whereas the older generic descriptor list repeats that constant. Their
memories agree exactly; the proof retains the compact emitted instructions.
-- @ref LLP 0002.003#34-producers — adapt the shared-value store optimization to existing descriptor semantics.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option Elab.async false
attribute [-simp] Lower.exec_memory

theorem levelStores_mem (s : Arm64.State) (first second : Nat) (value : Addr) :
    (Lower.execList (compactConstant 0 value ++ capture [(0,first),(0,second)]) s).mem =
    (Lower.execList (DescriptorInit.code [.constant first value,.constant second value]) s).mem := by
  simp only [capture_cons,capture,DescriptorInit.code,DescriptorInit.Op.code,constantSlot,
    List.flatMap_cons,List.flatMap_nil,List.append_nil,List.append_assoc,Lower.execList_append,
    compactMemoryAt_store _ .x 0 6 _ (by decide) (by decide) (by decide),
    compactMemoryAt_store_other _ .x 0 6 6 _ (by decide) (by decide),
    compactMemoryAt_store_other _ .x 0 6 0 _ (by decide) (by decide),
    compactConstant_other _ 0 6 _ (by decide),compactConstant_value,compactConstant_mem,
    Arm64.Size.bytes,BitVec.setWidth_eq]

def descriptorOps {ctx : Certificate.Context} (homes : EntryHomes ctx) : List DescriptorInit.Op :=
  DescriptorInit.ingress ctx.program.entry homes.source homes.tokens homes.refusals homes.levels homes.saved
    ctx.frame.offset homes.logicalLength.offset homes.tokenCapacity.offset

def derivedCode {ctx : Certificate.Context} (homes : EntryHomes ctx) : List Arm64.Instr :=
  DescriptorInit.code homes.beforeLevels ++ compactConstant 0 (BitVec.ofNat 64 ctx.program.entry.levelCount) ++
    capture homes.levelSlots ++ homes.savedBase.code

theorem descriptorOp_mem_congr (op : DescriptorInit.Op) (s t : Arm64.State)
    (hm : s.mem = t.mem) (hb : s.x 6 = t.x 6) :
    (Lower.execList op.code s).mem = (Lower.execList op.code t).mem := by
  rw [DescriptorInit.Op.mem,DescriptorInit.Op.mem,hm,hb]

attribute [local irreducible] Lower.execList DescriptorInit.Op.value

theorem derivedCode_mem {ctx : Certificate.Context} (homes : EntryHomes ctx) (s : Arm64.State) :
    (Lower.execList (derivedCode homes) s).mem =
      (Lower.execList (DescriptorInit.code (descriptorOps homes)) s).mem := by
  let before := Lower.execList (DescriptorInit.code homes.beforeLevels) s
  let levels := compactConstant 0 (BitVec.ofNat 64 ctx.program.entry.levelCount) ++ capture homes.levelSlots
  let repeated := DescriptorInit.code
    [.constant (ctx.frame.offset+homes.levels.lengthOffset) (BitVec.ofNat 64 ctx.program.entry.levelCount),
     .constant (ctx.frame.offset+homes.saved.lengthOffset) (BitVec.ofNat 64 ctx.program.entry.levelCount)]
  have hm : (Lower.execList levels before).mem = (Lower.execList repeated before).mem :=
    levelStores_mem before _ _ _
  have hb : (Lower.execList levels before).x 6 = (Lower.execList repeated before).x 6 := by
    simp only [levels,repeated,Lower.execList_append,capture_other _ _ 6 (by decide),
      compactConstant_other _ 0 6 _ (by decide),DescriptorInit.code_base]
  have hstandard : DescriptorInit.code (descriptorOps homes) =
      DescriptorInit.code homes.beforeLevels ++ repeated ++ homes.savedBase.code := by
    simp only [descriptorOps,DescriptorInit.ingress,EntryHomes.beforeLevels,EntryHomes.savedBase,
      DescriptorInit.code,List.flatMap_cons,List.flatMap_nil,List.append_nil,List.append_assoc,repeated]
  have hactual : derivedCode homes = DescriptorInit.code homes.beforeLevels ++ levels ++ homes.savedBase.code := by
    simp only [derivedCode,levels,List.append_assoc]
  have he := descriptorOp_mem_congr homes.savedBase (Lower.execList levels before)
    (Lower.execList repeated before) hm hb
  simpa only [hstandard,hactual,Lower.execList_append] using he

#print axioms levelStores_mem
#print axioms derivedCode_mem
end Validator.Lower.FragmentV1.Simulation.Boundary
