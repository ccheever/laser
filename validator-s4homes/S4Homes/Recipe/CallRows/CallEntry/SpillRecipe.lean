import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.Window

/-!
[observed] Port of S3 spill syntax instantiated with the executable allocator builder.
-- @ref LLP 0002.003#118-s4-the-route — locate the unchanged full-slot spill code.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1 Validator.Lower.FragmentV1.Recipe
open Simulation.Frames (registerCode)
set_option backward.isDefEq.respectTransparency false

theorem registerCode_recipe (layout : FunctionFrame) (load : Bool) :
    R3.ActionCode (S4Homes.spill layout load) (registerCode layout load layout.homes) := by
  have aux (homes : List Home) : R3.ActionCode (do
      for h in homes do
        if let some r := h.register then
          FragmentV1Alloc.slot load (FragmentV1Alloc.homeRegister r) layout h.offset)
      (registerCode layout load homes) := by
    induction homes with
    | nil => exact R3.action_pure
    | cons home homes ih =>
      intro s
      simp only [List.forIn_cons, StateT.run_bind, StateT.run_pure]
      cases hr : home.register with
      | none =>
        simpa [hr, pure, Except.pure, bind, Except.bind, StateT.run,
          StateT.bind, StateT.pure, registerCode] using ih s
      | some r =>
        have hs := R3.action_memoryAt load .x r 6 (layout.offset + home.offset) s
        change (FragmentV1Alloc.slot load (FragmentV1Alloc.homeRegister r) layout home.offset).run s = _ at hs
        simp only [bind, pure, StateT.run, StateT.bind, StateT.pure] at hs ⊢
        rw [hs]
        have tail := ih {s with items :=
          ((compactMemoryAt load .x r 6 (layout.offset + home.offset)).reverse.map Encode.Item.instruction) ++ s.items}
        simpa [StateT.run, StateT.bind, StateT.pure, pure, Except.pure, bind, Except.bind,
          registerCode, hr, List.reverse_append, List.map_append, List.append_assoc] using tail
  exact aux layout.homes

#print axioms registerCode_recipe
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
