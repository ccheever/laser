import Validator.Lower.FragmentV1.Simulation.Boundary.Prologue
import Validator.Lower.FragmentV1.Simulation.Boundary.Egress

/-!
[inferred] The rest of entry preparation zeroes only nonparameters and
reloads the two scalar ABI parameters after all scratch-register use.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — preserve captured parameter homes while initializing the body relation.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 Recipe
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem then_pure_unit (action : Certificate.Build Unit) : (do action; pure ()) = action := by
  change (action >>= fun _ => pure ()) = action
  have hf : (fun _ : Unit => (pure () : Certificate.Build Unit)) = pure := by
    funext value
    cases value
    rfl
  rw [hf, bind_pure]

theorem action_for_if {α : Type} (xs : List α) (pred : α → Bool)
    (f : α → Certificate.Build Unit) (code : α → List Arm64.Instr)
    (hf : ∀ a, ActionCode (f a) (code a)) :
    ActionCode (do for a in xs do if pred a then f a)
      ((xs.filter pred).flatMap code) := by
  induction xs with
  | nil => exact action_pure
  | cons a xs ih =>
    cases hp : pred a with
    | false =>
      simpa only [List.forIn_cons, hp, Bool.false_eq_true, ite_false, pure_bind,
        List.filter_cons, List.flatMap_cons, List.flatMap_nil, bind_assoc] using ih
    | true =>
      simpa only [List.forIn_cons, hp, ite_true, bind_assoc, pure_bind,
        List.filter_cons, List.flatMap_cons] using action_sequence _ _ _ _ (hf a) ih

def isParameter (fn : Function) (home : Home) : Bool :=
  fn.params.any fun param => match param with
    | .value name => name == home.name
    | .inout names => names.contains home.name
    | .buffer _ => false

def zeroSlots (fn : Function) (frame : FunctionFrame) : List RegisterSlot :=
  (frame.homes.filter (fun home => !isParameter fn home)).map
    (fun home => (0,frame.offset+home.offset))

def zeroBuilder (fn : Function) (frame : FunctionFrame) : Certificate.Build Unit := do
  Certificate.constant 0 0
  for home in frame.homes do
    if !isParameter fn home then Certificate.slot false 0 frame home.offset

theorem zero_recipe (fn : Function) (frame : FunctionFrame) :
    ActionCode (zeroBuilder fn frame) (compactConstant 0 0 ++ capture (zeroSlots fn frame)) := by
  have hslot (home : Home) : ActionCode (Certificate.slot false 0 frame home.offset)
      (compactMemoryAt false .x 0 6 (frame.offset+home.offset)) := by
    simpa only [Certificate.slot, show reg 0 = (0 : Arm64.Reg) by rfl,
      show reg 6 = (6 : Arm64.Reg) by rfl] using
      action_memoryAt false .x 0 6 (frame.offset+home.offset)
  have hz := action_for_if frame.homes (fun home => !isParameter fn home)
    (fun home => Certificate.slot false 0 frame home.offset)
    (fun home => compactMemoryAt false .x 0 6 (frame.offset+home.offset)) hslot
  have hc := action_sequence _ _ _ _ (action_constant 0 0) hz
  simpa only [zeroBuilder, zeroSlots, capture, List.flatMap_map,
    show reg 0 = (0 : Arm64.Reg) by rfl] using hc

def reloadHomeBuilder (frame : FunctionFrame) (home : Home) : Certificate.Build Unit := do
  if let some r := home.register then
    Certificate.memoryAt true (← Certificate.sizeOf home.ty) (Certificate.homeRegister r) 6
      (frame.offset+home.offset)

def reloadHomeSlots (frame : FunctionFrame) (home : Home) : List RegisterSlot :=
  home.register.toList.map (fun r => (r,frame.offset+home.offset))

theorem reloadHome_recipe (frame : FunctionFrame) (home : Home)
    (hty : home.ty = .int .w64 .unsigned .size) :
    ActionCode (reloadHomeBuilder frame home) (reload (reloadHomeSlots frame home)) := by
  cases hr : home.register with
  | none =>
    intro s
    simp only [reloadHomeBuilder, hr, reloadHomeSlots, Option.toList_none, List.map_nil, reload,
      List.flatMap_nil, List.reverse_nil, List.map_nil, List.nil_append]
    rfl
  | some r =>
    have hc := action_memoryAt true .x r 6 (frame.offset+home.offset)
    have hreg : Certificate.homeRegister r = reg r := rfl
    simpa only [reloadHomeBuilder, hr, hty, Certificate.sizeOf, lift_ok, pure_bind,
      reloadHomeSlots, Option.toList_some, List.map_cons, List.map_nil, reload,
      List.flatMap_cons, List.flatMap_nil, List.append_nil, hreg, show reg 6 = (6 : Arm64.Reg) by rfl] using hc

def reloadParametersBuilder (ctx : Certificate.Context) : Certificate.Build Unit := do
  for param in ctx.fn.params do
    if let .value name := param then
      let home ← Certificate.home ctx.frame name
      if let some r := home.register then
        Certificate.memoryAt true (← Certificate.sizeOf home.ty) (Certificate.homeRegister r) 6
          (ctx.frame.offset+home.offset)

theorem reloadParameters_recipe {ctx : Certificate.Context} (homes : EntryHomes ctx)
    (hp : ctx.fn.params = [.buffer ⟨ctx.program.entry.source,"u8",false⟩,
      .value ctx.program.entry.logicalLength, .buffer ⟨ctx.program.entry.tokens,"Token",true⟩,
      .value ctx.program.entry.tokenCapacity, .buffer ⟨ctx.program.entry.refusals,"Refusal",true⟩,
      .buffer ⟨ctx.program.entry.levels,"Level",true⟩, .buffer ⟨ctx.program.entry.saved,"Level",true⟩])
    (hn : homes.logicalLength.ty = .int .w64 .unsigned .size)
    (hc : homes.tokenCapacity.ty = .int .w64 .unsigned .size) :
    ActionCode (reloadParametersBuilder ctx)
      (reload (reloadHomeSlots ctx.frame homes.logicalLength ++ reloadHomeSlots ctx.frame homes.tokenCapacity)) := by
  have h := action_sequence _ _ _ _ (reloadHome_recipe ctx.frame homes.logicalLength hn)
    (reloadHome_recipe ctx.frame homes.tokenCapacity hc)
  cases hrn : homes.logicalLength.register <;> cases hrc : homes.tokenCapacity.register
  all_goals simpa only [reloadParametersBuilder, reloadHomeBuilder, hp, List.forIn_cons, List.forIn_nil,
    hrn, hrc, hn, hc, Certificate.sizeOf,
    homes.logicalLengthLookup, homes.tokenCapacityLookup, lift_ok, bind_assoc, pure_bind, then_pure_unit,
    reload, List.flatMap_append] using h

#print axioms zero_recipe
#print axioms reloadParameters_recipe
end Validator.Lower.FragmentV1.Simulation.Boundary
