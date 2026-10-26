import S4Homes.R4.SyntaxCompiler
import S4Homes.Recipe.CompilerFacts

/-!
[observed] Ports the matching proved `S4Homes/R4/SyntaxCompiler.lean` row.
[inferred] Only configured builders and expression slices vary; primitive
syntax laws, the defined-only home relation and runtime recipes are reused.
-- @ref LLP 0002.003#118-s4-the-route — transport the proved homes row to atomic operands.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R4Syntax
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open R4.Syntax
open CompilerFacts
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem compiled_parts (p : Program) (candidate : AllocationCandidate) (image : Image)
    (compiled : (compiler atomicWide).compile_with p candidate = .ok image) :
    ∃ symbolic resolved,
      recipeProgram atomicWide p candidate = .ok symbolic ∧
      resolveSymbolic p symbolic = .ok resolved ∧
      image.entryOffset = 0 ∧ image.intentions = resolved.instructions ∧
      image.nodes = resolved.nodes ∧ image.calls = resolved.calls ∧
      ∃ pools, Encode.placePools p.constants (4*resolved.instructions.length) = .ok pools ∧
        image.poolOffsets = pools.offsets := by
  obtain ⟨raw, emitted, rfl⟩ := CompilerFacts.compiled_raw p candidate image compiled
  obtain ⟨shape, noLanes⟩ := CompilerFacts.compiled_shape p candidate _ compiled
  unfold emitImageRaw at emitted
  simp only [decide_eq_true shape, Bool.not_true, Bool.false_eq_true, ite_false, noLanes] at emitted
  cases prep : p.functions.all (fun fn => Certificate.loopPreparationsSupported fn.body) <;>
    simp only [prep, Bool.not_true, Bool.not_false, Bool.false_eq_true, ite_true, ite_false] at emitted
  · cases emitted
  obtain ⟨symbolic, lowered, emitted⟩ := bind_ok _ _ _ emitted
  change recipeProgram atomicWide p candidate = .ok symbolic at lowered
  unfold layoutSymbolic at emitted
  obtain ⟨resolved, resolution, layout⟩ := bind_ok _ _ _ emitted
  obtain ⟨entry, instructions, nodes, calls, pools, hp, offsets⟩ :=
    layoutResolved_fields p candidate resolved raw layout
  exact ⟨symbolic, resolved, lowered, resolution, entry, instructions, nodes, calls,
    pools, hp, offsets⟩

#print axioms layoutResolved_fields
#print axioms compiled_parts
end Validator.Lower.FragmentV1.S4Homes.Recipe.R4Syntax
