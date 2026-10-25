import Validator.Lower.FragmentV1.Simulation.Boundary.ReturnRecipe
import Validator.Lower.FragmentV1.Simulation.Boundary.InstructionSlice

/-!
[inferred] The root egress is the compact recipe actually appended by the
certificate. Its label is located by the same global label collection.
-- @ref LLP 0002.003#34-producers — locate the final external return in the actual image.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 FragmentV1Machine Certificate Recipe
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def threeOffsets (r0 r1 r2 : Nat) : Fin 3 → Nat := fun j =>
  if j = 0 then r0 else if j = 1 then r1 else r2

@[simp] theorem threeOffsets_zero (r0 r1 r2 : Nat) : threeOffsets r0 r1 r2 0 = r0 := rfl
@[simp] theorem threeOffsets_one (r0 r1 r2 : Nat) : threeOffsets r0 r1 r2 1 = r1 := rfl
@[simp] theorem threeOffsets_two (r0 r1 r2 : Nat) : threeOffsets r0 r1 r2 2 = r2 := rfl

def rootTailBuilder (ctx : Context) : Build Unit := do
  if ctx.frame.results.length > 3 then throw (.unsupported "entry has more than three results")
  for (offset,j) in ctx.frame.results.zipIdx do slot true (BitVec.ofNat 5 j) ctx.frame offset
  for j in [:10] do memoryAt true .x (BitVec.ofNat 5 (19+j)) 6 (8*j)
  slot true 30 ctx.frame ctx.frame.savedLink
  ins (.branchReg 30 true)

theorem rootTail_recipe (ctx : Context) (r0 r1 r2 : Nat) (hr : ctx.frame.results = [r0,r1,r2]) :
    ActionCode (rootTailBuilder ctx) (egress (threeOffsets (ctx.frame.offset+r0)
      (ctx.frame.offset+r1) (ctx.frame.offset+r2)) (ctx.frame.offset+ctx.frame.savedLink)) := by
  simp only [rootTailBuilder,hr,List.length_cons,List.length_nil,show ¬(3 > 3) from by omega,
    ite_false,List.zipIdx_cons,List.zipIdx_nil,List.map_cons,List.map_nil,
    Std.Legacy.Range.forIn_eq_forIn_range',Std.Legacy.Range.size,List.range',List.forIn_cons,
    List.forIn_nil,bind_assoc,pure_bind,Certificate.slot]
  simp only [egress,reload,exitSlots,hostSlots,List.finRange_succ,List.finRange_zero,
    List.map_cons,List.map_nil,List.flatMap_append,List.flatMap_cons,List.flatMap_nil,
    List.append_nil,List.append_assoc,threeOffsets_zero,threeOffsets_one,threeOffsets_two]
  repeat' first
    | exact action_pure
    | exact action_instruction _
    | exact action_memoryAt _ _ _ _ _
    | apply action_sequence
  all_goals first
    | exact action_memoryAt true .x 0 6 _
    | exact action_memoryAt true .x 1 6 _
    | exact action_memoryAt true .x 2 6 _
    | exact action_memoryAt true .x 30 6 _

theorem rootEgress_items (ctx : Context) (r0 r1 r2 : Nat) (hr : ctx.frame.results = [r0,r1,r2])
    (s t : BuildState) (h : (rootEgressBuilder ctx).run s = .ok ((),t)) :
    t.items.reverse = s.items.reverse ++ .label (returnLabel ctx.fn.name) ::
      (egress (threeOffsets (ctx.frame.offset+r0) (ctx.frame.offset+r1) (ctx.frame.offset+r2))
        (ctx.frame.offset+ctx.frame.savedLink)).map Item.instruction := by
  let marked : BuildState := {s with
    items := .label (returnLabel ctx.fn.name)::s.items
    nodes := ⟨ctx.fn.name,[],.endFunction,returnLabel ctx.fn.name,returnLabel ctx.fn.name,
      returnLabel ctx.fn.name,returnLabel ctx.fn.name,returnLabel ctx.fn.name⟩::s.nodes}
  have ht : (rootTailBuilder ctx).run marked = .ok ((),t) := h
  rw [rootTail_recipe ctx r0 r1 r2 hr marked] at ht
  have he := (Prod.mk.inj (Except.ok.inj ht)).2
  rw [← he]
  simp only [marked,List.reverse_append,List.reverse_cons,List.reverse_reverse,
    ← List.map_reverse,List.append_assoc,List.singleton_append]

theorem root_function_egress (ctx : Context) (r0 r1 r2 : Nat) (results : ctx.frame.results = [r0,r1,r2])
    (hf : ctx.allocation.frames.find? (·.function == ctx.fn.name) = some ctx.frame)
    (ht : staticFrame ctx.program ctx.fn = .ok ctx.types)
    (hl : ctx.locations = ctx.frame.homes.foldl (fun map home => map.insert home.name home) {})
    (hr : ctx.fn.name = ctx.program.entry.function) (head : BuildState)
    (h : lowerFunctionState ctx.program ctx.allocation ctx.fn 0 = .ok head) :
    ∃ before, head.items.reverse = before ++ .label (returnLabel ctx.fn.name) ::
      (egress (threeOffsets (ctx.frame.offset+r0) (ctx.frame.offset+r1) (ctx.frame.offset+r2))
        (ctx.frame.offset+ctx.frame.savedLink)).map Item.instruction := by
  have run := lowerFunctionState_run _ _ _ 0 head h
  rw [lowerFunction_entry_factor ctx hf ht hl hr] at run
  obtain ⟨_,s1,_,run⟩ := bind_run_success _ _ {fresh := 0} head () run
  obtain ⟨_,s2,_,run⟩ := bind_run_success _ _ s1 head () run
  obtain ⟨_,s3,_,run⟩ := bind_run_success _ _ s2 head () run
  exact ⟨s3.items.reverse,rootEgress_items ctx r0 r1 r2 results s3 head run⟩

#print axioms rootTail_recipe
#print axioms root_function_egress
end Validator.Lower.FragmentV1.Simulation.Boundary
