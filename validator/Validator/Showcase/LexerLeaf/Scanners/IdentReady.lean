import Validator.Showcase.LexerLeaf.Scanners.IdentFrame

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — fresh identifier frame and decreasing call rank.

namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {c : Config} {start limit : Nat} {dst : Name}
theorem ident_ready (fresh : ∀ cell, c.state.nextCell ≤ cell → c.state.cells cell = none)
    (rank : 1 < callRank c.frame.function)
    (ranks : ∀ caller ∈ c.callers, 1 < callRank caller.frame.function) :
    FrameReady LaserFragment.fn_945 (identCallee a c dst start limit) := by
  refine ⟨rfl,rfl,rfl,ident_frame_distinct _ _,?_,?_,?_,?_,?_,?_⟩
  · intro b hb
    change b ∈ (identFrame c.state.nextCell _).bindings at hb
    simp only [identFrame,List.mem_cons,List.mem_nil_iff,or_false] at hb
    rcases hb with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
    all_goals
      refine ⟨by dsimp [identCallee,State.setCell]; omega,by dsimp [identCallee,State.setCell]; omega,?_⟩
      intro v hv
      simp (disch := omega) [identCallee,State.setCell,fresh,Ty.accepts,u64] at hv ⊢
      all_goals cases hv; rfl
  · intro b hb d hd
    apply roots_coherent _ (ident_frame_decl_roots _ _) b d hb hd
    rw [ident_frame_roots]
    exact List.Pairwise.map _ (fun _ _ h he => h (Nat.add_left_cancel he)) List.nodup_range
  · intro n hn
    change n ∈ ["start@811","limit@824"] at hn
    rcases List.mem_cons.mp hn with rfl | hn
    · exact ⟨u64 start,by simp (disch := omega) [identCallee,identFrame,Frame.read,Frame.binding,
        List.find?,State.setCell,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]⟩
    · have he : n = "limit@824" := List.mem_singleton.mp hn
      subst n
      exact ⟨u64 limit,by simp (disch := omega) [identCallee,identFrame,Frame.read,Frame.binding,
        List.find?,State.setCell,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]⟩
  · intro b hb hn
    change b.decl.name ∉ ["start@811","limit@824"] at hn
    change b ∈ (identFrame c.state.nextCell _).bindings at hb
    simp only [identFrame,List.mem_cons,List.mem_nil_iff,or_false] at hb
    rcases hb with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
    all_goals simp (disch := omega) [identCallee,paramNames,State.setCell,fresh] at hn ⊢
  · intro cell hc
    change c.state.nextCell+68 ≤ cell at hc
    have h0 : cell ≠ c.state.nextCell := by omega
    have h1 : cell ≠ c.state.nextCell+1 := by omega
    simp [identCallee,State.setCell,fresh cell (by omega),h0,h1]
  · intro caller hc
    change caller ∈ ⟨c.frame,c.todo,[dst]⟩ :: c.callers at hc
    rcases List.mem_cons.mp hc with rfl | hc
    · exact rank
    · exact ranks caller hc


#print axioms ident_ready
end Validator.Showcase.FragmentV1.Lexer.Scanners
