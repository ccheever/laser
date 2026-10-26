import S4Shape.V2.RootJoint.SnapshotTail
import S4Shape.V2.RootJoint.JointStages

-- @ref LLP 0002.003#118-s4-the-route — remove the closed saved-stack copy and refusal initialization from the snapshot residual.
namespace S4Shape.V2.RootJoint.SnapshotCopy
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open RootMemory RootSplit Snapshot Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

structure FrontReady (a : EntryInput) (l : Line) (s : LexState) (c : Config) : Prop where
  facts : LineFacts a c l
  current : Current a c s l.header.count
  nref : s.nref = l.header.s.nref
  line : s.line = l.header.s.line+1
  base : s.base = l.header.s.base
  depth : s.depth ≤ s.base
  stack : IndentStack a c a.scratch l.header.count s.base
  ledger : Ledger a s l.header.count
  inputs : Inputs c [("indent@6095",u64 (l.pos-s.base)),("saved_count@6571",u64 l.header.count),("saved_depth@6599",u64 s.depth)]

def FrontReplay (a : EntryInput) : Prop := ∀ (l : Line) c d,
  LineReady a c l → Stages.StatePair a (.lineTail l.header.s.base) c d →
  d.todo = .stmt Stages.lineTail :: Stages.marker l.header.s.base a.n →
  ∃ t u s, Path a c t ∧ Nonempty (ByteLockstep.Prefix (rootWrites a) d u) ∧ FrontReady a l s t ∧
    Stages.StatePair a (.lineTail l.header.s.base) t u ∧
    Inputs u [("indent@6095",u64 (l.pos-s.base)),("saved_count@6571",u64 l.header.count),("saved_depth@6599",u64 s.depth)] ∧
    t.todo = .stmt (right Snapshot.snapshot) :: .stmt afterSnapshot :: marker l.header.s.base a.n ∧
    u.todo = .stmt (right snapshot) :: .stmt Stages.afterSnapshot :: Stages.marker l.header.s.base a.n

theorem snapshot_joint (front : FrontReplay a) (base : Nat) :
    JointStages.StageTransition a (.lineTail base) (fun stage => stage = .afterSnapshot base) := by
  intro c d ⟨⟨⟨l,baseEq,ready⟩,pair,todoV⟩,_⟩ _
  subst base
  obtain ⟨p,q,s,beforeF,⟨beforeV⟩,source,paired,inputsV,pTodo,qTodo⟩ := front l c d ready pair todoV
  let restF := Task.stmt afterSnapshot :: marker l.header.s.base a.n
  let restV := Task.stmt Stages.afterSnapshot :: Stages.marker l.header.s.base a.n
  have savedReads : Inputs p [("saved_count@6571",u64 l.header.count),("saved_depth@6599",u64 s.depth)] :=
    fun nv member => source.inputs nv (List.mem_cons_of_mem _ member)
  obtain ⟨t,u,tailF,⟨tailV⟩,effectF,effectV,current,stack,saved,afterPair,keptF,keptV,refusalF,refusalV,tailTodo⟩ :=
    tail_replay a {p with todo := restF} {q with todo := restV} s l.header.count s.depth
      (current_todo source.current _) source.stack source.depth (AttributeStep.pair_todo paired _ _) savedReads
  have actualF : Path a p t := by
    have path := path_of_checked tailF effectF
    rw [Split.restore_todo pTodo] at path
    exact path
  have actualV : ByteLockstep.Prefix (rootWrites a) q u := by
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
  have nextPair : Stages.StatePair a (.afterSnapshot l.header.s.base) t u := by
    refine ⟨afterPair.memory,afterPair.buffers,afterPair.live,afterPair.callers,?_,afterPair.bufferDistinct⟩
    intro name member
    rcases List.mem_append.mp member with line | extra
    · exact afterPair.reads name line
    · simp only [List.mem_cons,List.not_mem_nil,or_false] at extra
      rcases extra with rfl | rfl | rfl
      · exact (keptInputsF ("indent@6095",u64 (l.pos-s.base)) (by simp)).trans (keptInputsV ("indent@6095",u64 (l.pos-s.base)) (by simp)).symm
      · exact (keptInputsF ("saved_count@6571",u64 l.header.count) (by simp)).trans (keptInputsV ("saved_count@6571",u64 l.header.count) (by simp)).symm
      · exact (keptInputsF ("saved_depth@6599",u64 s.depth) (by simp)).trans (keptInputsV ("saved_depth@6599",u64 s.depth) (by simp)).symm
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
  have final : Stages.Aligned a (.afterSnapshot l.header.s.base) t u :=
    ⟨⟨l,s,s.depth,rfl,snapshotReady⟩,nextPair,tailTodo⟩
  exact ⟨t,u,⟨⟨allF.count,positive,allF.steps,allV⟩⟩,.afterSnapshot l.header.s.base,rfl,
    final,refusalV ("refusal@6753",u32 0) (by simp)⟩

theorem snapshot_of_front (front : FrontReplay a) (base : Nat) :
    Stages.StageTransition a (.lineTail base) (fun stage => stage = .afterSnapshot base) := by
  intro c d aligned selected
  obtain ⟨t,u,chunk,next,allowed,after,_⟩ := snapshot_joint front base c d ⟨aligned,trivial⟩ selected
  exact ⟨t,u,chunk,next,allowed,after⟩

#print axioms snapshot_joint
#print axioms snapshot_of_front
end S4Shape.V2.RootJoint.SnapshotCopy
