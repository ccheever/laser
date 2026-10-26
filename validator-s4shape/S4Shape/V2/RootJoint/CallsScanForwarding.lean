import S4Shape.V2.RootJoint.CallsScanPrepared

-- @ref LLP 0002.003#118-s4-the-route — retain the exact root-to-helper names of all nine scan borrows for the final caller relation.
namespace S4Shape.V2.RootJoint.Indentation.Scan
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def borrowNames : List (Name × Name) :=
  (LexState.names "s@5117").zip (LexState.names "s@1319") ++ [("bad_col@6782","bad_col@1360")]

def Forwarding (names : List (Name × Name)) (caller base : Config) : Prop :=
  ∀ pair ∈ names, ∃ b e, caller.frame.binding pair.1 = .ok b ∧ base.frame.binding pair.2 = .ok e ∧ e.cell = b.cell

theorem forwarding_of_state (state : StateForwarding "s@5117" "s@1319" caller base)
    (bad : ∃ b e, caller.frame.binding "bad_col@6782" = .ok b ∧ base.frame.binding "bad_col@1360" = .ok e ∧ e.cell = b.cell) :
    Forwarding borrowNames caller base := by
  obtain ⟨slots,bundle,entered⟩ := state
  intro pair member
  simp only [borrowNames,LexState.names,List.zip_cons_cons,List.zip_nil_left,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with (rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl)|rfl
  · exact ⟨⟨⟨"s@5117.ntok",.int .w64 .unsigned .size,"s@5117"⟩,slots.ntok,slots.root⟩,⟨⟨"s@1319.ntok",.int .w64 .unsigned .size,"s@1319"⟩,slots.ntok,slots.root⟩,bundle.lookup ⟨⟨"s@5117.ntok",.int .w64 .unsigned .size,"s@5117"⟩,slots.ntok,slots.root⟩ (by simp [stateBindings]),entered ⟨⟨"s@1319.ntok",.int .w64 .unsigned .size,"s@1319"⟩,slots.ntok,slots.root⟩ (by simp [stateBindings]),rfl⟩
  · exact ⟨⟨⟨"s@5117.nref",.int .w64 .unsigned .size,"s@5117"⟩,slots.nref,slots.root⟩,⟨⟨"s@1319.nref",.int .w64 .unsigned .size,"s@1319"⟩,slots.nref,slots.root⟩,bundle.lookup ⟨⟨"s@5117.nref",.int .w64 .unsigned .size,"s@5117"⟩,slots.nref,slots.root⟩ (by simp [stateBindings]),entered ⟨⟨"s@1319.nref",.int .w64 .unsigned .size,"s@1319"⟩,slots.nref,slots.root⟩ (by simp [stateBindings]),rfl⟩
  · exact ⟨⟨⟨"s@5117.depth",.int .w64 .unsigned .size,"s@5117"⟩,slots.depth,slots.root⟩,⟨⟨"s@1319.depth",.int .w64 .unsigned .size,"s@1319"⟩,slots.depth,slots.root⟩,bundle.lookup ⟨⟨"s@5117.depth",.int .w64 .unsigned .size,"s@5117"⟩,slots.depth,slots.root⟩ (by simp [stateBindings]),entered ⟨⟨"s@1319.depth",.int .w64 .unsigned .size,"s@1319"⟩,slots.depth,slots.root⟩ (by simp [stateBindings]),rfl⟩
  · exact ⟨⟨⟨"s@5117.line",.int .w32 .unsigned .machine,"s@5117"⟩,slots.line,slots.root⟩,⟨⟨"s@1319.line",.int .w32 .unsigned .machine,"s@1319"⟩,slots.line,slots.root⟩,bundle.lookup ⟨⟨"s@5117.line",.int .w32 .unsigned .machine,"s@5117"⟩,slots.line,slots.root⟩ (by simp [stateBindings]),entered ⟨⟨"s@1319.line",.int .w32 .unsigned .machine,"s@1319"⟩,slots.line,slots.root⟩ (by simp [stateBindings]),rfl⟩
  · exact ⟨⟨⟨"s@5117.base",.int .w64 .unsigned .size,"s@5117"⟩,slots.base,slots.root⟩,⟨⟨"s@1319.base",.int .w64 .unsigned .size,"s@1319"⟩,slots.base,slots.root⟩,bundle.lookup ⟨⟨"s@5117.base",.int .w64 .unsigned .size,"s@5117"⟩,slots.base,slots.root⟩ (by simp [stateBindings]),entered ⟨⟨"s@1319.base",.int .w64 .unsigned .size,"s@1319"⟩,slots.base,slots.root⟩ (by simp [stateBindings]),rfl⟩
  · exact ⟨⟨⟨"s@5117.seen",.int .w64 .unsigned .size,"s@5117"⟩,slots.seen,slots.root⟩,⟨⟨"s@1319.seen",.int .w64 .unsigned .size,"s@1319"⟩,slots.seen,slots.root⟩,bundle.lookup ⟨⟨"s@5117.seen",.int .w64 .unsigned .size,"s@5117"⟩,slots.seen,slots.root⟩ (by simp [stateBindings]),entered ⟨⟨"s@1319.seen",.int .w64 .unsigned .size,"s@1319"⟩,slots.seen,slots.root⟩ (by simp [stateBindings]),rfl⟩
  · exact ⟨⟨⟨"s@5117.first",.int .w32 .unsigned .machine,"s@5117"⟩,slots.first,slots.root⟩,⟨⟨"s@1319.first",.int .w32 .unsigned .machine,"s@1319"⟩,slots.first,slots.root⟩,bundle.lookup ⟨⟨"s@5117.first",.int .w32 .unsigned .machine,"s@5117"⟩,slots.first,slots.root⟩ (by simp [stateBindings]),entered ⟨⟨"s@1319.first",.int .w32 .unsigned .machine,"s@1319"⟩,slots.first,slots.root⟩ (by simp [stateBindings]),rfl⟩
  · exact ⟨⟨⟨"s@5117.second",.int .w32 .unsigned .machine,"s@5117"⟩,slots.second,slots.root⟩,⟨⟨"s@1319.second",.int .w32 .unsigned .machine,"s@1319"⟩,slots.second,slots.root⟩,bundle.lookup ⟨⟨"s@5117.second",.int .w32 .unsigned .machine,"s@5117"⟩,slots.second,slots.root⟩ (by simp [stateBindings]),entered ⟨⟨"s@1319.second",.int .w32 .unsigned .machine,"s@1319"⟩,slots.second,slots.root⟩ (by simp [stateBindings]),rfl⟩
  · exact bad

theorem source_forwarding {start finish available : Nat} (setup : Setup a c d s start finish available) : Forwarding borrowNames c setup.core.source :=
  forwarding_of_state setup.sourceState setup.sourceBad

theorem target_forwarding {start finish available : Nat} (setup : Setup a c d s start finish available) : Forwarding borrowNames d setup.core.target :=
  forwarding_of_state setup.targetState setup.targetBad

#print axioms forwarding_of_state
end S4Shape.V2.RootJoint.Indentation.Scan
