import S4Shape.V2.Prep.EmitParent
import S4Shape.V2.Prep.Readonly

-- @ref LLP 0002.003#118-s4-the-route — derive emit's caller policy from the eight actual forwarded fields.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000

def StateForwarding (stem formalStem : Name) (caller base : Config) : Prop :=
  ∃ slots, StateBundle caller stem slots ∧
    ∀ b ∈ stateBindings formalStem slots, base.frame.binding b.decl.name = .ok b

theorem stateForwarding_emit_readonly (parent : EmitParent)
    (forwarded : StateForwarding parent.stem "s@989" caller base)
    (calleeNames : inoutNames fn = LexState.names "s@989")
    (mutableNtok : parent = .scan → "s@1319.ntok" ∈ mutable) :
    ForwardedReadonly parent.fn fn mutable ["s@989.ntok"] caller base := by
  obtain ⟨slots,bundle,entered⟩ := forwarded
  intro name formal
  rw [calleeNames] at formal
  simp only [LexState.names,List.mem_cons,List.not_mem_nil,or_false] at formal
  rcases formal with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · refine ⟨parent.stem ++ ".ntok",⟨⟨"s@989.ntok",.int .w64 .unsigned .size,"s@989"⟩,slots.ntok,slots.root⟩,
      ⟨⟨parent.stem ++ ".ntok",.int .w64 .unsigned .size,parent.stem⟩,slots.ntok,slots.root⟩,
      entered ⟨⟨"s@989.ntok",.int .w64 .unsigned .size,"s@989"⟩,slots.ntok,slots.root⟩ (by simp [stateBindings]),
      bundle.lookup ⟨⟨parent.stem ++ ".ntok",.int .w64 .unsigned .size,parent.stem⟩,slots.ntok,slots.root⟩ (by simp [stateBindings]),rfl,?_⟩
    intro formal readonly
    cases parent with
    | scan => exact False.elim (readonly (mutableNtok rfl))
    | root =>
      change "s@5117.ntok" ∈ ["n@4773","tok_cap@4807"] at formal
      simp at formal
  · refine ⟨parent.stem ++ ".nref",⟨⟨"s@989.nref",.int .w64 .unsigned .size,"s@989"⟩,slots.nref,slots.root⟩,
      ⟨⟨parent.stem ++ ".nref",.int .w64 .unsigned .size,parent.stem⟩,slots.nref,slots.root⟩,
      entered ⟨⟨"s@989.nref",.int .w64 .unsigned .size,"s@989"⟩,slots.nref,slots.root⟩ (by simp [stateBindings]),
      bundle.lookup ⟨⟨parent.stem ++ ".nref",.int .w64 .unsigned .size,parent.stem⟩,slots.nref,slots.root⟩ (by simp [stateBindings]),rfl,?_⟩
    intros; decide
  · refine ⟨parent.stem ++ ".depth",⟨⟨"s@989.depth",.int .w64 .unsigned .size,"s@989"⟩,slots.depth,slots.root⟩,
      ⟨⟨parent.stem ++ ".depth",.int .w64 .unsigned .size,parent.stem⟩,slots.depth,slots.root⟩,
      entered ⟨⟨"s@989.depth",.int .w64 .unsigned .size,"s@989"⟩,slots.depth,slots.root⟩ (by simp [stateBindings]),
      bundle.lookup ⟨⟨parent.stem ++ ".depth",.int .w64 .unsigned .size,parent.stem⟩,slots.depth,slots.root⟩ (by simp [stateBindings]),rfl,?_⟩
    intros; decide
  · refine ⟨parent.stem ++ ".line",⟨⟨"s@989.line",.int .w32 .unsigned .machine,"s@989"⟩,slots.line,slots.root⟩,
      ⟨⟨parent.stem ++ ".line",.int .w32 .unsigned .machine,parent.stem⟩,slots.line,slots.root⟩,
      entered ⟨⟨"s@989.line",.int .w32 .unsigned .machine,"s@989"⟩,slots.line,slots.root⟩ (by simp [stateBindings]),
      bundle.lookup ⟨⟨parent.stem ++ ".line",.int .w32 .unsigned .machine,parent.stem⟩,slots.line,slots.root⟩ (by simp [stateBindings]),rfl,?_⟩
    intros; decide
  · refine ⟨parent.stem ++ ".base",⟨⟨"s@989.base",.int .w64 .unsigned .size,"s@989"⟩,slots.base,slots.root⟩,
      ⟨⟨parent.stem ++ ".base",.int .w64 .unsigned .size,parent.stem⟩,slots.base,slots.root⟩,
      entered ⟨⟨"s@989.base",.int .w64 .unsigned .size,"s@989"⟩,slots.base,slots.root⟩ (by simp [stateBindings]),
      bundle.lookup ⟨⟨parent.stem ++ ".base",.int .w64 .unsigned .size,parent.stem⟩,slots.base,slots.root⟩ (by simp [stateBindings]),rfl,?_⟩
    intros; decide
  · refine ⟨parent.stem ++ ".seen",⟨⟨"s@989.seen",.int .w64 .unsigned .size,"s@989"⟩,slots.seen,slots.root⟩,
      ⟨⟨parent.stem ++ ".seen",.int .w64 .unsigned .size,parent.stem⟩,slots.seen,slots.root⟩,
      entered ⟨⟨"s@989.seen",.int .w64 .unsigned .size,"s@989"⟩,slots.seen,slots.root⟩ (by simp [stateBindings]),
      bundle.lookup ⟨⟨parent.stem ++ ".seen",.int .w64 .unsigned .size,parent.stem⟩,slots.seen,slots.root⟩ (by simp [stateBindings]),rfl,?_⟩
    intros; decide
  · refine ⟨parent.stem ++ ".first",⟨⟨"s@989.first",.int .w32 .unsigned .machine,"s@989"⟩,slots.first,slots.root⟩,
      ⟨⟨parent.stem ++ ".first",.int .w32 .unsigned .machine,parent.stem⟩,slots.first,slots.root⟩,
      entered ⟨⟨"s@989.first",.int .w32 .unsigned .machine,"s@989"⟩,slots.first,slots.root⟩ (by simp [stateBindings]),
      bundle.lookup ⟨⟨parent.stem ++ ".first",.int .w32 .unsigned .machine,parent.stem⟩,slots.first,slots.root⟩ (by simp [stateBindings]),rfl,?_⟩
    intros; decide
  · refine ⟨parent.stem ++ ".second",⟨⟨"s@989.second",.int .w32 .unsigned .machine,"s@989"⟩,slots.second,slots.root⟩,
      ⟨⟨parent.stem ++ ".second",.int .w32 .unsigned .machine,parent.stem⟩,slots.second,slots.root⟩,
      entered ⟨⟨"s@989.second",.int .w32 .unsigned .machine,"s@989"⟩,slots.second,slots.root⟩ (by simp [stateBindings]),
      bundle.lookup ⟨⟨parent.stem ++ ".second",.int .w32 .unsigned .machine,parent.stem⟩,slots.second,slots.root⟩ (by simp [stateBindings]),rfl,?_⟩
    intros; decide

theorem emit_readonly_policy (parent : EmitParent)
    (setup : CallSetup p fn caller base) (lookup : p.function setup.name = .ok fn)
    (live : LiveFrame parent.fn caller) (ready : FrameReady parent.fn entry) (frame : caller.frame = entry.frame)
    (destinations : setup.destinations = [])
    (forwarded : StateForwarding parent.stem "s@989" caller base)
    (calleeNames : inoutNames fn = LexState.names "s@989")
    (mutableNtok : parent = .scan → "s@1319.ntok" ∈ mutable) :
    ReadonlyPolicy setup parent.fn mutable ["s@989.ntok"] := by
  apply readonlyPolicy_of_forwarded setup lookup live setup.bindings
  · rw [frame]; exact frameReady_formal_bindings ready
  · intro name _ _; rw [destinations]; simp
  · exact stateForwarding_emit_readonly parent forwarded calleeNames mutableNtok

#print axioms emit_readonly_policy
end S4Shape.Callee
