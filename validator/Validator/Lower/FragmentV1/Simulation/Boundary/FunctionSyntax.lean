import Validator.Lower.FragmentV1.Simulation.Boundary.Preparation
import Validator.Lower.FragmentV1.Simulation.Boundary.StatementRoot
import Validator.Lower.FragmentV1.Simulation.Boundary.Context

/-!
[inferred] Factor the actual root builder into preparation, body and egress,
retaining the first body's source node and instruction label in the output.
-- @ref LLP 0002.003#34-producers — extract an actual entry prefix from successful lowering.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 Certificate Recipe
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def rootExits (name : Name) : Exits := ⟨returnLabel name,returnLabel name,returnLabel name⟩

def preparationBuilder (ctx : Context) : Build Unit := do
  ingress ctx
  zeroBuilder ctx.fn ctx.frame
  reloadParametersBuilder ctx

def preparationCode {ctx : Context} (homes : EntryHomes ctx) : List Arm64.Instr :=
  homes.ingressCode ++ (compactConstant 0 0 ++ capture (zeroSlots ctx.fn ctx.frame)) ++
    reload (reloadHomeSlots ctx.frame homes.logicalLength ++ reloadHomeSlots ctx.frame homes.tokenCapacity)

theorem preparation_recipe {ctx : Context} (homes : EntryHomes ctx)
    (hp : ctx.fn.params = [.buffer ⟨ctx.program.entry.source,"u8",false⟩,
      .value ctx.program.entry.logicalLength, .buffer ⟨ctx.program.entry.tokens,"Token",true⟩,
      .value ctx.program.entry.tokenCapacity, .buffer ⟨ctx.program.entry.refusals,"Refusal",true⟩,
      .buffer ⟨ctx.program.entry.levels,"Level",true⟩, .buffer ⟨ctx.program.entry.saved,"Level",true⟩])
    (hn : homes.logicalLength.ty = .int .w64 .unsigned .size)
    (hc : homes.tokenCapacity.ty = .int .w64 .unsigned .size) :
    ActionCode (preparationBuilder ctx) (preparationCode homes) := by
  have hr := action_sequence _ _ _ _ (ingress_recipe homes)
    (action_sequence _ _ _ _ (zero_recipe ctx.fn ctx.frame) (reloadParameters_recipe homes hp hn hc))
  simpa only [preparationBuilder, preparationCode, List.append_assoc] using hr

def rootEgressBuilder (ctx : Context) : Build Unit := do
  mark (returnLabel ctx.fn.name)
  addNode ctx [] .endFunction (returnLabel ctx.fn.name) (returnLabel ctx.fn.name) (rootExits ctx.fn.name)
  if ctx.frame.results.length > 3 then throw (.unsupported "entry has more than three results")
  for (offset,j) in ctx.frame.results.zipIdx do slot true (BitVec.ofNat 5 j) ctx.frame offset
  for j in [:10] do memoryAt true .x (BitVec.ofNat 5 (19+j)) 6 (8*j)
  slot true 30 ctx.frame ctx.frame.savedLink
  ins (.branchReg 30 true)

theorem option_bind {α β γ : Type} (value : Option α) (some_ : α → Build β) (none_ : Build β)
    (next : β → Build γ) :
    ((match value with | some a => some_ a | none => none_) >>= next) =
      match value with | some a => some_ a >>= next | none => none_ >>= next := by
  cases value <;> rfl

theorem lowerFunction_entry_factor (ctx : Context)
    (hf : ctx.allocation.frames.find? (·.function == ctx.fn.name) = some ctx.frame)
    (ht : staticFrame ctx.program ctx.fn = .ok ctx.types)
    (hl : ctx.locations = ctx.frame.homes.foldl (fun map home => map.insert home.name home) {})
    (hr : ctx.fn.name = ctx.program.entry.function) :
    lowerFunction ctx.program ctx.allocation ctx.fn = (do
      mark (functionLabel ctx.fn.name)
      preparationBuilder ctx
      statement ctx [] (rootExits ctx.fn.name) .endFunction ctx.fn.body
      rootEgressBuilder ctx) := by
  cases ctx with
  | mk p allocation fn frame types locations =>
    simp only at hf ht hl hr
    subst locations
    simp only [lowerFunction, hf, requireSome, ht, fromIR, Except.mapError, lift_ok, pure_bind]
    simp only [hr, beq_self_eq_true, ite_true]
    simp only [preparationBuilder, zeroBuilder, isParameter, reloadParametersBuilder,
      reloadHomeBuilder, rootEgressBuilder, rootExits, bind_assoc, pure_bind, then_pure_unit]
    simp only [option_bind, bind_assoc, pure_bind, hr]
    rfl

attribute [local irreducible] Growing StateT.bind StateT.pure StateT.lift expression statement

theorem growing_rootEgress (ctx : Context) : Growing (rootEgressBuilder ctx) := by
  unfold rootEgressBuilder
  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
  repeat' first
    | exact growing_pure _
    | exact growing_ins _
    | exact growing_mark _
    | exact growing_addNode _ _ _ _ _ _
    | exact growing_memoryAt _ _ _ _ _
    | exact growing_slot _ _ _ _
    | exact growing_throw _
    | apply growing_forIn
    | apply growing_bind
    | (intro)
    | split

attribute [local semireducible] Growing StateT.bind StateT.pure StateT.lift

theorem bind_run_success {α β : Type} (action : Build α) (next : α → Build β)
    (s t : BuildState) (value : β) (h : (action >>= next).run s = .ok (value,t)) :
    ∃ result middle, action.run s = .ok (result,middle) ∧ (next result).run middle = .ok (value,t) := by
  change (do let (a,middle) ← action.run s; (next a).run middle) = _ at h
  cases ha : action.run s with
  | error e => simp [ha, bind, Except.bind] at h
  | ok pair =>
    rcases pair with ⟨result,middle⟩
    exact ⟨result,middle,rfl,by simpa only [ha,bind,Except.bind] using h⟩

theorem lowerFunctionState_run (p : Program) (candidate : AllocationCandidate) (fn : Function)
    (fresh : Nat) (output : BuildState) (h : lowerFunctionState p candidate fn fresh = .ok output) :
    (lowerFunction p candidate fn).run {fresh} = .ok ((),output) := by
  unfold lowerFunctionState at h
  cases hr : (lowerFunction p candidate fn).run {fresh} with
  | error e => simp [hr,bind,Except.bind] at h
  | ok pair =>
    rcases pair with ⟨unit,body⟩
    cases unit
    have hb : body = output := by simpa [hr,bind,Except.bind,pure,Except.pure] using h
    subst body
    rfl

theorem prepared_function_root (ctx : Context) (code : List Arm64.Instr) (output : BuildState)
    (hf : ctx.allocation.frames.find? (·.function == ctx.fn.name) = some ctx.frame)
    (ht : staticFrame ctx.program ctx.fn = .ok ctx.types)
    (hl : ctx.locations = ctx.frame.homes.foldl (fun map home => map.insert home.name home) {})
    (hr : ctx.fn.name = ctx.program.entry.function)
    (hc : ActionCode (preparationBuilder ctx) code)
    (h : lowerFunctionState ctx.program ctx.allocation ctx.fn 0 = .ok output) :
    Extends (markedStatement ctx [] (rootExits ctx.fn.name) ctx.fn.body
      {items := code.reverse.map Item.instruction ++ [.label (functionLabel ctx.fn.name)]}) output := by
  have hrun := lowerFunctionState_run _ _ _ 0 output h
  rw [lowerFunction_entry_factor ctx hf ht hl hr] at hrun
  let captured : BuildState := {items := [.label (functionLabel ctx.fn.name)]}
  let prepared : BuildState := {items := code.reverse.map Item.instruction ++ captured.items}
  change (do
    let (_,middle) ← (preparationBuilder ctx).run captured
    (do statement ctx [] (rootExits ctx.fn.name) .endFunction ctx.fn.body
        rootEgressBuilder ctx).run middle) = .ok ((),output) at hrun
  rw [hc captured] at hrun
  simp only [bind,Except.bind] at hrun
  obtain ⟨unit, body, hb, he⟩ := bind_run_success _ _ prepared output () hrun
  cases unit
  have hg := growing_rootEgress ctx
  unfold Growing at hg
  exact (statement_root_extends ctx [] (rootExits ctx.fn.name) .endFunction ctx.fn.body
    prepared body hb).trans (hg body () output he)

#print axioms lowerFunction_entry_factor
#print axioms preparation_recipe
#print axioms prepared_function_root
end Validator.Lower.FragmentV1.Simulation.Boundary
