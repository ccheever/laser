import S4Shape.V2.Root.ProgressLiteralHeader

/-!
[inferred] Outer-loop admission and the finished-input path are closed. The
physical front residual begins at the body, after the actual checks/rank step.
-- @ref LLP 0002.003#118-s4-the-route — reuse the frozen header path while replaying literal loop administration.
-/
namespace S4Shape.V2.RootProgress.Literal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open Hoare.CoreRules
set_option maxRecDepth 32768
set_option maxHeartbeats 600000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

/-- Physical-line search, trim, indentation search and blank/comment routing.
The outer header's annotation, condition and rank have already executed. -/
def PhysicalFrontReplay (af av : EntryInput) : Prop :=
  ∀ h c d, RootSplit.HeaderInv af h → h.s.base < af.n →
    ReadPath lexerS3 af RootPhysical.keep h.c c → RootInvariant af c h.s h.count →
    Inputs c [("n@4773",u64 af.n),("tok_cap@4807",u64 af.tokenCapacity),("consumed@5293",u64 af.n)] →
    c.todo = .stmt RootSplit.body :: RootSplit.marker h.s.base af.n →
    StatePair af headerNames c d → d.todo = .stmt body :: marker h.s.base af.n →
    ∃ t u, RootSplit.Path af c t ∧ Nonempty (ReplayPrefix av d u) ∧ PhysicalPair af h t u

private theorem header_kept (name : Name) (member : name ∈ headerNames) : name ∈ RootPhysical.keep := by
  simp only [headerNames,RootSplit.Observation.keep,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals simp [RootPhysical.keep,LexState.names]

theorem pair_after_header (af : EntryInput) (h : RootSplit.Head) (c d : Config)
    (paired : HeaderPair af h d) (read : ReadPath lexerS3 af RootPhysical.keep h.c c)
    (todo : List Task) : StatePair af headerNames c {d with todo := todo} := by
  obtain ⟨count,path,safe,immutable,frame,callers,effect⟩ := read
  refine ⟨Split.live_todo paired.1.live _,paired.1.callers,?_,?_,?_⟩
  · intro name member
    rw [frame]
    exact paired.1.descriptors name member
  · intro name member
    rw [frame]
    change h.c.frame.read {c.state with accesses := h.c.state.accesses} name = d.frame.read d.state name
    rw [effect.1.2.2.2.2.2 name (header_kept name member)]
    exact paired.1.reads name member
  · intro addr member
    rw [effect.1.2.1,effect.1.2.2.1]
    exact paired.1.memory addr member

private theorem exited_after_header (af : EntryInput) (h : RootSplit.Head) (c : Config)
    (inv : RootSplit.HeaderInv af h) (read : ReadPath lexerS3 af RootPhysical.keep h.c c)
    (root : RootInvariant af c h.s h.count)
    (constants : Inputs c [("n@4773",u64 af.n),("tok_cap@4807",u64 af.tokenCapacity),("consumed@5293",u64 af.n)])
    (finished : h.s.base = af.n) (todo : c.todo = RootSplit.outerRest) : RootSplit.Exited af c := by
  have finite := RootPhysical.path_of_read inv.2.2.1 read
  have cur : RootSplit.Current af c h.s h.count := by
    rcases root with ⟨buf,bounded,nref,line,depth,refs,reads,tokens,refusals,stack,budget⟩
    refine ⟨buf,Split.live_after inv.2.2.1 finite.effect,finite.effect.2.1.trans inv.2.2.2.1,bounded,?_,tokens,refusals⟩
    intro nv member
    simp only [List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with state | rfl | rfl | rfl
    · exact reads nv (List.mem_append_left _ state)
    · exact reads _ (by simp)
    · exact constants _ (by simp)
    · exact constants _ (by simp)
  refine ⟨h.s,h.count,af.n,cur,?_,by omega,by omega,?_,?_,?_,?_,todo⟩
  · have := root.2.2.2.1; omega
  · intro _; exact ⟨finished,rfl⟩
  · simpa only [← finished] using root.2.2.2.2.2.2.2.2.2.1
  · simpa only [RootBudget,pendingNewline,finished] using root.2.2.2.2.2.2.2.2.2.2
  · intro nv member
    rcases List.mem_singleton.mp member with rfl
    exact constants _ (by simp)

theorem physical_replay_of_front (af av : EntryInput) (front : PhysicalFrontReplay af av) : PhysicalReplay af av := by
  intro h d inv paired
  obtain ⟨c,source,root,constants,todo⟩ := RootPhysical.header_admission af h inv
  let pending : List Task := if h.s.base < af.n then (Task.stmt body :: marker h.s.base af.n) else outerRest
  let v := {d with todo := pending}
  obtain ⟨prefix_⟩ := literal_header_admission af av h d inv paired
  have statePair : StatePair af headerNames c v := pair_after_header af h c d paired source pending
  have sourcePath := RootPhysical.path_of_read inv.2.2.1 source
  by_cases inside : h.s.base < af.n
  · have sourceTodo : c.todo = .stmt RootSplit.body :: RootSplit.marker h.s.base af.n := by
      simpa only [inside,↓reduceIte] using todo
    have variantTodo : v.todo = .stmt body :: marker h.s.base af.n := by simp only [v,pending,inside,↓reduceIte]
    obtain ⟨t,u,path,⟨rest⟩,result⟩ := front h c v inv inside source root constants sourceTodo statePair variantTodo
    exact ⟨t,u,sourcePath.trans path,⟨prefix_.trans rest⟩,result⟩
  · have finished : h.s.base = af.n := by
      have bounded : h.s.base ≤ af.n := inv.1.2.1.2.2.2.2.1
      omega
    have sourceTodo : c.todo = RootSplit.outerRest := by simpa only [inside,↓reduceIte] using todo
    have exited := exited_after_header af h c inv source root constants finished sourceTodo
    exact ⟨c,v,sourcePath,⟨prefix_⟩,Or.inl (Or.inl ⟨exited,statePair,by simp only [v,pending,inside,↓reduceIte]⟩)⟩

#print axioms physical_replay_of_front
end S4Shape.V2.RootProgress.Literal
