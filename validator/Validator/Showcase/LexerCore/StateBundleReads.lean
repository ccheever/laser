import Validator.Showcase.LexerCore.ScanStateBundle

/-!
[inferred] Read initialized borrowed state directly from its abstract cell slots.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — initialized inout arguments.
-/
namespace Validator.Showcase.FragmentV1.Lexer
open Hoare.CoreRules

def StateSlots.Holds (slots : StateSlots) (state : State) (s : LexState) : Prop :=
  state.cells slots.ntok = some (u64 s.ntok) ∧ state.cells slots.nref = some (u64 s.nref) ∧
  state.cells slots.depth = some (u64 s.depth) ∧ state.cells slots.line = some (u32 s.line) ∧
  state.cells slots.base = some (u64 s.base) ∧ state.cells slots.seen = some (u64 s.seen) ∧
  state.cells slots.first = some (u32 s.first) ∧ state.cells slots.second = some (u32 s.second)

 theorem StateBundle.lookup (bundle : StateBundle c stem slots) (b : Binding)
    (member : b ∈ stateBindings stem slots) : c.frame.binding b.decl.name = .ok b := by
  apply bundle.2.1 (b.decl.name,b)
  simp only [stateBindings,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals simp [LexState.names,stateBindings]

 theorem StateBundle.holds (bundle : StateBundle c stem slots) (reads : Inputs c (s.values stem)) :
    slots.Holds c.state s := by
  have one (name : Name) (ty : Ty) (cell : Nat) (value : Value)
      (member : (Binding.mk ⟨name,ty,stem⟩ cell slots.root) ∈ stateBindings stem slots)
      (input : (name,value) ∈ s.values stem) : c.state.cells cell = some value := by
    have lookup := bundle.lookup _ member
    have read := reads (name,value) input
    simp only [Frame.read,lookup,Bind.bind,Except.bind] at read
    cases h : c.state.cells cell with
    | none => simp [h,Option.toExcept] at read
    | some actual => simpa [h,Option.toExcept] using read
  exact ⟨one (stem++".ntok") (.int .w64 .unsigned .size) _ _ (by simp [stateBindings]) (by simp [LexState.values]),
    one (stem++".nref") (.int .w64 .unsigned .size) _ _ (by simp [stateBindings]) (by simp [LexState.values]),
    one (stem++".depth") (.int .w64 .unsigned .size) _ _ (by simp [stateBindings]) (by simp [LexState.values]),
    one (stem++".line") (.int .w32 .unsigned .machine) _ _ (by simp [stateBindings]) (by simp [LexState.values]),
    one (stem++".base") (.int .w64 .unsigned .size) _ _ (by simp [stateBindings]) (by simp [LexState.values]),
    one (stem++".seen") (.int .w64 .unsigned .size) _ _ (by simp [stateBindings]) (by simp [LexState.values]),
    one (stem++".first") (.int .w32 .unsigned .machine) _ _ (by simp [stateBindings]) (by simp [LexState.values]),
    one (stem++".second") (.int .w32 .unsigned .machine) _ _ (by simp [stateBindings]) (by simp [LexState.values])⟩

#print axioms StateBundle.holds
end Validator.Showcase.FragmentV1.Lexer
