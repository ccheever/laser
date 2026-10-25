import Validator.Lower.FragmentV1.Simulation.Boundary.Capture
import Validator.Lower.FragmentV1.Simulation.Boundary.StatementBuilder

/-!
[inferred] Exact syntax of the entry argument capture and descriptor derivation.
The lookup record contains allocation data and computation equalities only.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — connect the real certificate prologue to proved physical recipes.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 Recipe
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

structure EntryHomes (ctx : Certificate.Context) where
  source : DescriptorHome
  tokens : DescriptorHome
  refusals : DescriptorHome
  levels : DescriptorHome
  saved : DescriptorHome
  logicalLength : Home
  tokenCapacity : Home
  sourceLookup : Certificate.descriptor ctx.frame ctx.program.entry.source = .ok source
  tokensLookup : Certificate.descriptor ctx.frame ctx.program.entry.tokens = .ok tokens
  refusalsLookup : Certificate.descriptor ctx.frame ctx.program.entry.refusals = .ok refusals
  levelsLookup : Certificate.descriptor ctx.frame ctx.program.entry.levels = .ok levels
  savedLookup : Certificate.descriptor ctx.frame ctx.program.entry.saved = .ok saved
  logicalLengthLookup : Certificate.home ctx.frame ctx.program.entry.logicalLength = .ok logicalLength
  tokenCapacityLookup : Certificate.home ctx.frame ctx.program.entry.tokenCapacity = .ok tokenCapacity

def EntryHomes.arguments {ctx : Certificate.Context} (homes : EntryHomes ctx) : Fin 7 → Nat :=
  fun j => ctx.frame.offset + match j.val with
    | 0 => homes.source.baseOffset
    | 1 => homes.logicalLength.offset
    | 2 => homes.tokens.baseOffset
    | 3 => homes.tokenCapacity.offset
    | 4 => homes.refusals.baseOffset
    | 5 => homes.levels.baseOffset
    | _ => ctx.frame.temporaries[63]!

def initializeDescriptor : DescriptorInit.Op → Certificate.Build Unit
  | .constant target value => do
    Certificate.constant 0 value
    Certificate.memoryAt false .x 0 6 target
  | .copy target source => do
    Certificate.memoryAt true .x 0 6 source
    Certificate.memoryAt false .x 0 6 target
  | .add target source delta => do
    Certificate.memoryAt true .x 0 6 source
    Certificate.constant 1 delta
    Certificate.addReg 0 0 1
    Certificate.memoryAt false .x 0 6 target

theorem descriptor_recipe (op : DescriptorInit.Op) : ActionCode (initializeDescriptor op) op.code := by
  cases op with
  | constant target value =>
    exact action_sequence _ _ _ _ (action_constant 0 value) (action_memoryAt false .x 0 6 target)
  | copy target source =>
    exact action_sequence _ _ _ _ (action_memoryAt true .x 0 6 source) (action_memoryAt false .x 0 6 target)
  | add target source delta =>
    have hc := action_sequence _ _ _ _ (action_memoryAt true .x 0 6 source)
      (action_sequence _ _ _ _ (action_constant 1 delta)
        (action_sequence _ _ _ _ (action_instruction (Recipe.add 0 0 1))
          (action_memoryAt false .x 0 6 target)))
    simpa only [initializeDescriptor, DescriptorInit.Op.code, addSlot, List.append_assoc,
      Certificate.addReg, Recipe.add, show reg 0 = (0 : Arm64.Reg) by rfl,
      show reg 1 = (1 : Arm64.Reg) by rfl, show reg 6 = (6 : Arm64.Reg) by rfl] using hc

theorem action_for {α : Type} (xs : List α) (f : α → Certificate.Build Unit)
    (code : α → List Arm64.Instr) (hf : ∀ a, ActionCode (f a) (code a)) :
    ActionCode (do for a in xs do f a) (xs.flatMap code) := by
  induction xs with
  | nil => exact action_pure
  | cons a xs ih =>
    simpa only [List.forIn_cons, bind_assoc, pure_bind, List.flatMap_cons] using
      action_sequence _ _ _ _ (hf a) ih

def EntryHomes.beforeLevels {ctx : Certificate.Context} (homes : EntryHomes ctx) : List DescriptorInit.Op :=
  [.add (ctx.frame.offset+homes.source.lengthOffset) (ctx.frame.offset+homes.logicalLength.offset)
      (BitVec.ofNat 64 ctx.program.entry.paddingBytes),
   .copy (ctx.frame.offset+homes.tokens.lengthOffset) (ctx.frame.offset+homes.tokenCapacity.offset),
   .constant (ctx.frame.offset+homes.refusals.lengthOffset) 20]

def EntryHomes.levelSlots {ctx : Certificate.Context} (homes : EntryHomes ctx) : List RegisterSlot :=
  [(0,ctx.frame.offset+homes.levels.lengthOffset),(0,ctx.frame.offset+homes.saved.lengthOffset)]

def EntryHomes.savedBase {ctx : Certificate.Context} (homes : EntryHomes ctx) : DescriptorInit.Op :=
  .add (ctx.frame.offset+homes.saved.baseOffset) (ctx.frame.offset+homes.levels.baseOffset)
    (BitVec.ofNat 64 (ctx.program.entry.levelCount*ctx.program.entry.levelStride))

def EntryHomes.ingressCode {ctx : Certificate.Context} (homes : EntryHomes ctx) : List Arm64.Instr :=
  capture (rawSaveSlots homes.arguments (ctx.frame.offset+ctx.frame.savedLink)) ++
    DescriptorInit.code homes.beforeLevels ++
    compactConstant 0 (BitVec.ofNat 64 ctx.program.entry.levelCount) ++
    capture homes.levelSlots ++ homes.savedBase.code

theorem lift_ok (value : α) : (liftM (Except.ok value : Certificate.LowerM α) : Certificate.Build α) = pure value := rfl

theorem ingress_factor {ctx : Certificate.Context} (homes : EntryHomes ctx) :
    Certificate.ingress ctx = (do
      (do for slot in rawSaveSlots homes.arguments (ctx.frame.offset+ctx.frame.savedLink) do
        Certificate.memoryAt false .x (reg slot.1) 6 slot.2)
      (do for op in homes.beforeLevels do initializeDescriptor op)
      Certificate.constant 0 (BitVec.ofNat 64 ctx.program.entry.levelCount)
      (do for slot in homes.levelSlots do Certificate.memoryAt false .x (reg slot.1) 6 slot.2)
      initializeDescriptor homes.savedBase) := by
  simp only [Certificate.ingress, homes.sourceLookup, homes.tokensLookup, homes.refusalsLookup,
    homes.levelsLookup, homes.savedLookup, homes.logicalLengthLookup, homes.tokenCapacityLookup,
    lift_ok, pure_bind]
  simp only [EntryHomes.arguments, rawSaveSlots, captureSlots, hostSlots, EntryHomes.beforeLevels,
    EntryHomes.levelSlots, EntryHomes.savedBase, initializeDescriptor, Certificate.slot,
    Std.Legacy.Range.forIn_eq_forIn_range', Std.Legacy.Range.size, List.range',
    List.finRange_succ, List.finRange_zero, List.map_cons, List.map_nil,
    List.cons_append, List.nil_append, List.forIn_cons, List.forIn_nil,
    bind_assoc, pure_bind]
  rfl

theorem ingress_recipe {ctx : Certificate.Context} (homes : EntryHomes ctx) :
    ActionCode (Certificate.ingress ctx) homes.ingressCode := by
  rw [ingress_factor homes]
  have hc := action_sequence _ _ _ _
    (capture_recipe (rawSaveSlots homes.arguments (ctx.frame.offset+ctx.frame.savedLink)))
    (action_sequence _ _ _ _
      (action_for homes.beforeLevels initializeDescriptor (·.code) descriptor_recipe)
      (action_sequence _ _ _ _ (action_constant 0 (BitVec.ofNat 64 ctx.program.entry.levelCount))
        (action_sequence _ _ _ _ (capture_recipe homes.levelSlots) (descriptor_recipe homes.savedBase))))
  simpa only [EntryHomes.ingressCode, DescriptorInit.code, bind_assoc, pure_bind, List.append_assoc,
    show reg 0 = (0 : Arm64.Reg) by rfl] using hc

#print axioms descriptor_recipe
#print axioms ingress_factor
#print axioms ingress_recipe
end Validator.Lower.FragmentV1.Simulation.Boundary
