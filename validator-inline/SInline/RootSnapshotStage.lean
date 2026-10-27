import SInline.RootSnapshotFront
import SInline.RootCheckpoints

-- @ref LLP 0002.003#118-s4-the-route — compose the complete actual inline snapshot stage while reusing V2's frozen readiness invariant and joint stage relation.
namespace SInline.RootSnapshotCopy
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.SnapshotCopy RootSplit Snapshot Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
theorem snapshot_joint (a : EntryInput) (base : Nat) (c d : Config)
    (facts : RootCheckpoints.Facts a (.lineTail base) c d) :
    ∃ t u, Nonempty (RootCheckpoints.Chunk a c d t u) ∧ RootCheckpoints.Facts a (.afterSnapshot base) t u := by
  obtain ⟨l,baseEq,ready⟩ := facts.source
  have pair := facts.pair
  have todoV : d.todo = .stmt RootCode.lineTail :: RootCode.marker l.header.s.base a.n := by
    rw [facts.todo]
    cases baseEq
    rfl
  subst base
  obtain ⟨p,q,s,beforeF,⟨beforeV⟩,source,paired,liveQ,inputsV,pTodo,qTodo⟩ := front l c d ready pair facts.live todoV
  let restF := Task.stmt afterSnapshot :: marker l.header.s.base a.n
  let restV := Task.stmt RootSnapshotCode.afterSnapshot :: RootCode.marker l.header.s.base a.n
  have savedReads : Inputs p [("saved_count@6571",u64 l.header.count),("saved_depth@6599",u64 s.depth)] :=
    fun nv member => source.inputs nv (List.mem_cons_of_mem _ member)
  obtain ⟨t,u,tailF,⟨tailV⟩,effectF,effectV,current,stack,saved,afterPair,keptF,keptV,refusalF,refusalV,tailTodo⟩ :=
    tail_replay a {p with todo := restF} {q with todo := restV} s l.header.count s.depth
      (current_todo source.current _) source.stack source.depth (AttributeStep.pair_todo paired _ _) (Split.live_todo liveQ _) savedReads
  have actualF : Path a p t := by
    have path := path_of_checked tailF effectF
    rw [Split.restore_todo pTodo] at path
    exact path
  rw [RootSnapshotCode.right_unchanged] at qTodo
  have liveU := Split.live_after (Split.live_todo liveQ _) effectV
  have actualV : RootPath.Prefix (rootWrites a) q u := by
    rw [Split.restore_todo qTodo] at tailV
    exact tailV
  have allF := beforeF.trans actualF
  have allV := beforeV.trans actualV
  have keptInputsF : Inputs t [("indent@6095",u64 (l.pos-s.base)),("saved_count@6571",u64 l.header.count),("saved_depth@6599",u64 s.depth)] := by
    intro nv member
    rw [keptF nv.1 (by
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl | rfl <;> simp [refusalKeep,keep])]
    exact source.inputs nv member
  have keptInputsV : Inputs u [("indent@6095",u64 (l.pos-s.base)),("saved_count@6571",u64 l.header.count),("saved_depth@6599",u64 s.depth)] := by
    intro nv member
    rw [keptV nv.1 (by
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl | rfl <;> simp [refusalKeep,keep])]
    exact inputsV nv member
  have facts := line_facts_after source.current.1 source.facts tailF.immutable
    (by
      intro nv member
      rw [keptF nv.1 (by
        simp only [List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with rfl | rfl | rfl | rfl | rfl <;> simp [refusalKeep,keep])]
      exact source.facts.2.2.2.2.2.2.2.2.2 nv member)
  have snapshotReady : SnapshotReady a t l s s.depth := by
    refine ⟨facts,current,source.nref,source.line,source.base,rfl,source.depth,stack,source.ledger,saved,?_,?_⟩
    · intro nv member
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl
      · exact keptInputsF ("indent@6095",u64 (l.pos-s.base)) (by simp)
      · exact refusalF ("refusal@6753",u32 0) (by simp)
    · cases tailF.segment <;> assumption
  have nextPair : Stages.StatePair a (.afterSnapshot l.header.s.base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) := by
    refine ⟨afterPair.memory,afterPair.buffers,afterPair.live,afterPair.callers,?_,afterPair.bufferDistinct⟩
    intro name member
    have declared := RootProjection.stage_names (.afterSnapshot l.header.s.base) name member
    have projected := Projection.named_read S4Shape.V2.shapeRoot inlineRoot u root_original_locals liveU.shape name declared
    rcases List.mem_append.mp member with line | extra
    · exact afterPair.reads name line
    · simp only [List.mem_cons,List.not_mem_nil,or_false] at extra
      rcases extra with rfl | rfl | rfl
      · exact (keptInputsF ("indent@6095",u64 (l.pos-s.base)) (by simp)).trans (projected.trans (keptInputsV ("indent@6095",u64 (l.pos-s.base)) (by simp))).symm
      · exact (keptInputsF ("saved_count@6571",u64 l.header.count) (by simp)).trans (projected.trans (keptInputsV ("saved_count@6571",u64 l.header.count) (by simp))).symm
      · exact (keptInputsF ("saved_depth@6599",u64 s.depth) (by simp)).trans (projected.trans (keptInputsV ("saved_depth@6599",u64 s.depth) (by simp))).symm
  have positive : 0 < allF.count := by
    cases number : allF.count with
    | zero =>
      have steps := allF.steps
      rw [number] at steps
      cases steps
      have sourceTodo := ready.2.2.2.2
      have targetTodo : c.todo = restF := by cases tailF.segment <;> assumption
      have impossible := (List.cons.inj (sourceTodo.symm.trans targetTodo)).1
      cases impossible
    | succ n => omega
  refine ⟨t,u,⟨⟨allF.count,positive,allF.steps,allV⟩⟩,⟨l,s,s.depth,rfl,snapshotReady⟩,nextPair,liveU,?_,?_⟩
  · rw [RootSnapshotCode.after_tasks]
    exact tailTodo
  · exact refusalV ("refusal@6753",u32 0) (by simp)

#print axioms snapshot_joint
end SInline.RootSnapshotCopy
