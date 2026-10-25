import S4Homes.R4.SyntaxAction
import S4Homes.R4.EntrySyntax

/-!
[observed] Adapted from `validator/Validator/Lower/FragmentV1/Simulation/Boundary/Prologue.lean`; S3 source stays unchanged.
[inferred] The S3 physical recipe is reused verbatim; these lemmas connect it
to the actual allocator builder instead of S3's separate certificate builder.
-- @ref LLP 0002.003#118-s4-the-route — the shortened ingress emits no zero prefix.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4.Syntax
open Showcase.FragmentV1 FragmentV1Alloc Recipe
open Encode (Item Label)
open Simulation.Boundary (EntryHomes reload reloadHomeSlots)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def metadata (ctx : S4Homes.Context) : Certificate.Context :=
  ⟨ctx.program, ctx.allocation, ctx.fn, ctx.frame, ctx.types, ctx.locations⟩

theorem home_eq (frame : FunctionFrame) (name : Name) :
    FragmentV1Alloc.home frame name = Certificate.home frame name := rfl

theorem descriptor_eq (frame : FunctionFrame) (name : Name) :
    FragmentV1Alloc.descriptor frame name = Certificate.descriptor frame name := rfl

theorem capture_recipe (slots : List RegisterSlot) :
    ActionCode (do for slot in slots do
      FragmentV1Alloc.memoryAt false .x (reg slot.1) 6 slot.2) (Simulation.Boundary.capture slots) := by
  induction slots with
  | nil => exact action_pure
  | cons slot slots ih =>
    simpa only [List.forIn_cons, bind_assoc, pure_bind, Simulation.Boundary.capture_cons,
      show reg 6 = (6 : Arm64.Reg) by rfl] using
      action_sequence _ _ _ _ (action_memoryAt false .x slot.1 6 slot.2) ih

def initializeDescriptor : DescriptorInit.Op → FragmentV1Alloc.Build Unit
  | .constant target value => do
    FragmentV1Alloc.constant 0 value
    FragmentV1Alloc.memoryAt false .x 0 6 target
  | .copy target source => do
    FragmentV1Alloc.memoryAt true .x 0 6 source
    FragmentV1Alloc.memoryAt false .x 0 6 target
  | .add target source delta => do
    FragmentV1Alloc.memoryAt true .x 0 6 source
    FragmentV1Alloc.constant 1 delta
    FragmentV1Alloc.addReg 0 0 1
    FragmentV1Alloc.memoryAt false .x 0 6 target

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
      FragmentV1Alloc.addReg, Recipe.add, show reg 0 = (0 : Arm64.Reg) by rfl,
      show reg 1 = (1 : Arm64.Reg) by rfl, show reg 6 = (6 : Arm64.Reg) by rfl] using hc

theorem action_for {α : Type} (xs : List α) (f : α → FragmentV1Alloc.Build Unit)
    (code : α → List Arm64.Instr) (hf : ∀ a, ActionCode (f a) (code a)) :
    ActionCode (do for a in xs do f a) (xs.flatMap code) := by
  induction xs with
  | nil => exact action_pure
  | cons a xs ih =>
    simpa only [List.forIn_cons, bind_assoc, pure_bind, List.flatMap_cons] using
      action_sequence _ _ _ _ (hf a) ih

theorem lift_ok (value : α) : (liftM (Except.ok value : FragmentV1Alloc.LowerM α) : FragmentV1Alloc.Build α) = pure value := rfl

theorem ingress_factor {ctx : S4Homes.Context} (homes : EntryHomes (metadata ctx)) :
    S4Homes.ingress ctx = (do
      (do for slot in rawSaveSlots homes.arguments (ctx.frame.offset+ctx.frame.savedLink) do
        FragmentV1Alloc.memoryAt false .x (reg slot.1) 6 slot.2)
      (do for op in homes.beforeLevels do initializeDescriptor op)
      FragmentV1Alloc.constant 0 (BitVec.ofNat 64 ctx.program.entry.levelCount)
      (do for slot in homes.levelSlots do FragmentV1Alloc.memoryAt false .x (reg slot.1) 6 slot.2)
      initializeDescriptor homes.savedBase) := by
  have sourceLookup : FragmentV1Alloc.descriptor ctx.frame ctx.program.entry.source = .ok homes.source := homes.sourceLookup
  have tokensLookup : FragmentV1Alloc.descriptor ctx.frame ctx.program.entry.tokens = .ok homes.tokens := homes.tokensLookup
  have refusalsLookup : FragmentV1Alloc.descriptor ctx.frame ctx.program.entry.refusals = .ok homes.refusals := homes.refusalsLookup
  have levelsLookup : FragmentV1Alloc.descriptor ctx.frame ctx.program.entry.levels = .ok homes.levels := homes.levelsLookup
  have savedLookup : FragmentV1Alloc.descriptor ctx.frame ctx.program.entry.saved = .ok homes.saved := homes.savedLookup
  have logicalLengthLookup : FragmentV1Alloc.home ctx.frame ctx.program.entry.logicalLength = .ok homes.logicalLength := homes.logicalLengthLookup
  have tokenCapacityLookup : FragmentV1Alloc.home ctx.frame ctx.program.entry.tokenCapacity = .ok homes.tokenCapacity := homes.tokenCapacityLookup
  simp only [S4Homes.ingress, sourceLookup, tokensLookup, refusalsLookup,
    levelsLookup, savedLookup, logicalLengthLookup, tokenCapacityLookup,
    lift_ok, pure_bind]
  simp only [EntryHomes.arguments, rawSaveSlots, captureSlots, hostSlots, EntryHomes.beforeLevels,
    EntryHomes.levelSlots, EntryHomes.savedBase, initializeDescriptor, FragmentV1Alloc.slot,
    Std.Legacy.Range.forIn_eq_forIn_range', Std.Legacy.Range.size, List.range',
    List.finRange_succ, List.finRange_zero, List.map_cons, List.map_nil,
    List.cons_append, List.nil_append, List.forIn_cons, List.forIn_nil,
    bind_assoc, pure_bind]
  rfl

theorem ingress_recipe {ctx : S4Homes.Context} (homes : EntryHomes (metadata ctx)) :
    ActionCode (S4Homes.ingress ctx) homes.ingressCode := by
  rw [ingress_factor homes]
  have hc := action_sequence _ _ _ _
    (capture_recipe (rawSaveSlots homes.arguments (ctx.frame.offset+ctx.frame.savedLink)))
    (action_sequence _ _ _ _
      (action_for homes.beforeLevels initializeDescriptor (·.code) descriptor_recipe)
      (action_sequence _ _ _ _ (action_constant 0 (BitVec.ofNat 64 ctx.program.entry.levelCount))
        (action_sequence _ _ _ _ (capture_recipe homes.levelSlots) (descriptor_recipe homes.savedBase))))
  simpa only [EntryHomes.ingressCode, metadata, DescriptorInit.code, bind_assoc, pure_bind, List.append_assoc,
    show reg 0 = (0 : Arm64.Reg) by rfl] using hc

def reloadHomeBuilder (frame : FunctionFrame) (home : Home) : Build Unit := do
  if let some r := home.register then
    memoryAt true .x (homeRegister r) 6 (frame.offset+home.offset)

theorem reloadHome_recipe (frame : FunctionFrame) (home : Home) :
    ActionCode (reloadHomeBuilder frame home) (reload (reloadHomeSlots frame home)) := by
  cases hr : home.register with
  | none =>
    intro s
    simp only [reloadHomeBuilder, hr, reloadHomeSlots, Option.toList_none, List.map_nil,
      Simulation.Boundary.reload, List.flatMap_nil]
    rfl
  | some r =>
    have hc := action_memoryAt true .x r 6 (frame.offset+home.offset)
    simpa only [reloadHomeBuilder, hr, reloadHomeSlots, Option.toList_some, List.map_cons,
      List.map_nil, Simulation.Boundary.reload, List.flatMap_cons, List.flatMap_nil,
      List.append_nil, show homeRegister r = reg r from rfl,
      show reg 6 = (6 : Arm64.Reg) from rfl] using hc

def reloadParametersBuilder (ctx : S4Homes.Context) : Build Unit := do
  for param in ctx.fn.params do
    if let .value name := param then
      let h ← home ctx.frame name
      if let some r := h.register then
        memoryAt true .x (homeRegister r) 6 (ctx.frame.offset+h.offset)

theorem then_pure_unit (action : Build Unit) : (do action; pure ()) = action := by
  change (action >>= fun _ => pure ()) = action
  have hf : (fun _ : Unit => (pure () : Build Unit)) = pure := by
    funext value; cases value; rfl
  rw [hf, bind_pure]

theorem reloadParameters_recipe {ctx : S4Homes.Context} (homes : EntryHomes (metadata ctx))
    (hp : ctx.fn.params = [.buffer ⟨ctx.program.entry.source,"u8",false⟩,
      .value ctx.program.entry.logicalLength, .buffer ⟨ctx.program.entry.tokens,"Token",true⟩,
      .value ctx.program.entry.tokenCapacity, .buffer ⟨ctx.program.entry.refusals,"Refusal",true⟩,
      .buffer ⟨ctx.program.entry.levels,"Level",true⟩, .buffer ⟨ctx.program.entry.saved,"Level",true⟩])
    (hn : homes.logicalLength.ty = .int .w64 .unsigned .size)
    (hc : homes.tokenCapacity.ty = .int .w64 .unsigned .size) :
    ActionCode (reloadParametersBuilder ctx)
      (reload (reloadHomeSlots ctx.frame homes.logicalLength ++ reloadHomeSlots ctx.frame homes.tokenCapacity)) := by
  have logicalLengthLookup : FragmentV1Alloc.home ctx.frame ctx.program.entry.logicalLength = .ok homes.logicalLength := homes.logicalLengthLookup
  have tokenCapacityLookup : FragmentV1Alloc.home ctx.frame ctx.program.entry.tokenCapacity = .ok homes.tokenCapacity := homes.tokenCapacityLookup
  have h := action_sequence _ _ _ _ (reloadHome_recipe ctx.frame homes.logicalLength)
    (reloadHome_recipe ctx.frame homes.tokenCapacity)
  cases hrn : homes.logicalLength.register <;> cases hrc : homes.tokenCapacity.register
  all_goals simpa only [reloadParametersBuilder, reloadHomeBuilder, hp, List.forIn_cons, List.forIn_nil,
    hrn, hrc, hn, hc, FragmentV1Alloc.sizeOf,
    logicalLengthLookup, tokenCapacityLookup, lift_ok, bind_assoc, pure_bind, then_pure_unit,
    Simulation.Boundary.reload, List.flatMap_append] using h

end Validator.Lower.FragmentV1.S4Homes.R4.Syntax
