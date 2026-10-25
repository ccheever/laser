import Validator.Showcase.LexerCore.StateBundleReads

/-!
[inferred] Borrowed-state descriptors remain usable as local cells and the
allocator evolve. Reads are equivalent to their initialized cell values.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — transport borrowed state across checked calls.
-/
namespace Validator.Showcase.FragmentV1.Lexer
open Hoare.CoreRules

 theorem StateBundle.after (bundle : StateBundle c stem slots) (frame : t.frame = c.frame)
    (next : c.state.nextCell ≤ t.state.nextCell) : StateBundle t stem slots := by
  rcases bundle with ⟨root,lookups,distinct,bounds,rootBound⟩
  refine ⟨by simpa only [frame] using root,by simpa only [frame] using lookups,distinct,?_,by omega⟩
  intro cell member
  have bound := bounds cell member
  omega

 theorem StateBundle.inputs (bundle : StateBundle c stem slots) (holds : slots.Holds c.state s) :
    Inputs c (s.values stem) := by
  have one (name : Name) (ty : Ty) (cell : Nat) (value : Value)
      (member : (Binding.mk ⟨name,ty,stem⟩ cell slots.root) ∈ stateBindings stem slots)
      (held : c.state.cells cell = some value) : c.frame.read c.state name = .ok value := by
    have lookup := bundle.lookup _ member
    simp [Frame.read,lookup,held,Option.toExcept,Bind.bind,Except.bind]
  intro nv member
  simp only [LexState.values,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact one _ (.int .w64 .unsigned .size) _ _ (by simp [stateBindings]) holds.1
  · exact one _ (.int .w64 .unsigned .size) _ _ (by simp [stateBindings]) holds.2.1
  · exact one _ (.int .w64 .unsigned .size) _ _ (by simp [stateBindings]) holds.2.2.1
  · exact one _ (.int .w32 .unsigned .machine) _ _ (by simp [stateBindings]) holds.2.2.2.1
  · exact one _ (.int .w64 .unsigned .size) _ _ (by simp [stateBindings]) holds.2.2.2.2.1
  · exact one _ (.int .w64 .unsigned .size) _ _ (by simp [stateBindings]) holds.2.2.2.2.2.1
  · exact one _ (.int .w32 .unsigned .machine) _ _ (by simp [stateBindings]) holds.2.2.2.2.2.2.1
  · exact one _ (.int .w32 .unsigned .machine) _ _ (by simp [stateBindings]) holds.2.2.2.2.2.2.2

#print axioms StateBundle.after
#print axioms StateBundle.inputs
end Validator.Showcase.FragmentV1.Lexer
