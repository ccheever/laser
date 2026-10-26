import S4Shape.V2.RootJoint.PhysicalFirstHalf

-- @ref LLP 0002.003#118-s4-the-route — reuse closed outer admission and paired first half, leaving only trim/space/blank routing.
namespace S4Shape.V2.RootJoint.Physical
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootMemory
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

/-- This begins at the actual trim call, after line increment, the complete
newline-search loop and next-line selection have executed on both sides. -/
def TailReplay (a : EntryInput) : Prop := ∀ (h : RootSplit.Head) c d physical,
  RootSplit.HeaderInv a h → h.s.base < a.n → h.s.base ≤ physical → physical ≤ a.n →
  h.s.base < RootPhysical.nextValue a physical →
  RootPhysical.Ready a (RootPhysical.raised h.s) h.count
    [("next@5638",u64 (RootPhysical.nextValue a physical)),("$callArgument67",u64 h.s.base),("$callArgument68",u64 physical)] c →
  RootSplit.Path a h.c c → c.state.mem = h.c.state.mem → c.state.initialized = h.c.state.initialized →
  Stages.StatePair a (.header h.previous) c d →
  Inputs d ([("next@5638",u64 (RootPhysical.nextValue a physical)),("physical_end@5453",u64 physical)] ++
    RootPhysical.env a (RootPhysical.raised h.s) h.count) →
  c.todo = .stmt RootPhysical.trimPosition :: .stmt RootPhysical.routeTail :: .stmt RootSplit.lineTail :: RootSplit.marker h.s.base a.n →
  d.todo = .stmt trimPosition :: .stmt routeTail :: .stmt Stages.lineTail :: Stages.marker h.s.base a.n →
  ∃ t u, RootSplit.Path a c t ∧ Nonempty (ByteLockstep.Prefix (rootWrites a) d u) ∧
    Stages.To a Stages.PhysicalExit t u

private theorem progress_pair (pair : Stages.StatePair a (.header h.previous) h.c d)
    (todo : d.todo = Stages.headTasks h.previous) : RootProgress.Literal.HeaderPair a h d :=
  ⟨⟨pair.live,pair.callers,pair.buffers,pair.reads,pair.memory⟩,todo⟩

theorem physical_of_tail (a : EntryInput) (tail : TailReplay a) (previous : Option (List Nat)) :
    Stages.StageTransition a (.header previous) Stages.PhysicalExit
      (fun c => c.frame.read c.state "s@5117.base" ≠ c.frame.read c.state "n@4773") := by
  intro c d ⟨⟨h,hc,hprevious,inv⟩,pair,todoV⟩ unequal
  subst c
  subst previous
  have cur := RootPhysical.header_current inv
  have baseRead := cur.2.2.2.2.1 ("s@5117.base",u64 h.s.base) (by simp [LexState.values])
  have nRead := cur.2.2.2.2.1 ("n@4773",u64 a.n) (by simp)
  have inside : h.s.base < a.n := by
    have bounded : h.s.base ≤ a.n := inv.1.2.1.2.2.2.2.1
    by_cases below : h.s.base < a.n
    · exact below
    · have equal : h.s.base = a.n := by omega
      exact False.elim (unequal (by rw [baseRead,nRead,equal]))
  obtain ⟨p,admitted,root,constants,pTodo⟩ := RootPhysical.header_admission a h inv
  have pTodo' : p.todo = .stmt RootSplit.body :: RootSplit.marker h.s.base a.n := by simpa only [inside,↓reduceIte] using pTodo
  have headerPair := progress_pair pair todoV
  obtain ⟨headerV⟩ := RootProgress.Literal.literal_header_admission a a h d inv headerPair
  let q := {d with todo := .stmt Stages.body :: Stages.marker h.s.base a.n}
  have variantHeader : ByteLockstep.Prefix (rootWrites a) d q :=
    ⟨headerV.count,by
      have path := headerV.steps
      simp only [inside,↓reduceIte] at path
      exact path,.refl _ _⟩
  have sourceHeader := RootPhysical.path_of_read inv.2.2.1 admitted
  have statePair := RootProgress.Literal.pair_after_header a h p d headerPair admitted q.todo
  have paired : Stages.StatePair a (.header h.previous) p q :=
    ⟨statePair.memory,statePair.descriptors,statePair.live,statePair.callers,statePair.reads,pair.bufferDistinct⟩
  have positive : 0 < sourceHeader.count := by
    cases number : sourceHeader.count with
    | zero =>
      have path := sourceHeader.steps
      rw [number] at path
      cases path
      have impossible := (List.cons.inj (inv.2.2.2.2.2.1.symm.trans pTodo')).1
      cases impossible
    | succ n => omega
  let restF := Task.stmt (.seq RootPhysical.trimPosition RootPhysical.routeTail) :: .stmt RootSplit.lineTail :: RootSplit.marker h.s.base a.n
  let restV := Task.stmt (.seq trimPosition routeTail) :: .stmt Stages.lineTail :: Stages.marker h.s.base a.n
  let f := {p with todo := restF}
  let v := {q with todo := restV}
  let midF := {p with todo := .stmt (RootSplit.left RootSplit.body) :: .stmt RootSplit.lineTail :: RootSplit.marker h.s.base a.n}
  have firstF : step lexerS3 p = .next midF := by
    have body : RootSplit.body = .seq (RootSplit.left RootSplit.body) RootSplit.lineTail := rfl
    have law := step_seq lexerS3 {p with todo := RootSplit.marker h.s.base a.n} (RootSplit.left RootSplit.body) RootSplit.lineTail
    rw [←body] at law
    change step lexerS3 {p with todo := .stmt RootSplit.body :: RootSplit.marker h.s.base a.n} = .next midF at law
    rw [Split.restore_todo pTodo'] at law
    exact law
  have secondF : step lexerS3 midF = .next {f with todo := .stmt RootPhysical.firstHalf :: f.todo} := by rfl
  have splitF : Steps lexerS3 2 p {f with todo := .stmt RootPhysical.firstHalf :: f.todo} :=
    .cons firstF (.single secondF)
  have splitV : Steps shapeProgram 2 q {v with todo := .stmt firstHalf :: v.todo} := by
    exact .cons (by rfl) (.single (by rfl))
  have sourceSplit : RootSplit.Path a p {f with todo := .stmt RootPhysical.firstHalf :: f.todo} := by
    have live := Split.live_after inv.2.2.1 sourceHeader.effect
    exact (Split.Path.todoStep a live firstF).trans
      (Split.Path.todoStep a (Split.live_todo live midF.todo) secondF)
  have current : RootSplit.Current a f h.s h.count := by
    rcases root with ⟨buffers,bounded,nref,line,depth,refusal,reads,tokens,refs,stack,budget⟩
    refine ⟨buffers,Split.live_todo (Split.live_after inv.2.2.1 sourceHeader.effect) _,
      sourceHeader.effect.2.1.trans inv.2.2.2.1,bounded,?_,tokens,refs⟩
    intro entry member
    rcases List.mem_append.mp member with state | member
    · exact reads entry (List.mem_append_left _ state)
    · simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl | rfl
      · exact reads _ (by simp)
      · exact constants _ (by simp)
      · exact constants _ (by simp)
  have ready : RootPhysical.Ready a h.s h.count [] f := ⟨current,by
    intro entry member
    rcases List.mem_singleton.mp member with rfl
    exact constants _ (by simp)⟩
  obtain ⟨t,u,physical,halfF,halfV,lower,upper,advanced,after,pairAfter,inputsAfter⟩ := first_half a h.s h.count f v
    ready (pair_todo paired _ _) inv.1.2.2.2.1 inside
  have halfSource := halfF.path current.2.1
  have beforeF := sourceHeader.trans (sourceSplit.trans halfSource)
  have beforeV := variantHeader.trans ((⟨2,splitV,.refl _ _⟩ : ByteLockstep.Prefix (rootWrites a) _ _).trans halfV.prefix)
  have tailF : t.todo = restF := by cases halfF.checked.segment <;> assumption
  have tailV : u.todo = restV := by cases halfV.checked.segment <;> assumption
  let x := {t with todo := .stmt RootPhysical.trimPosition :: .stmt RootPhysical.routeTail :: .stmt RootSplit.lineTail :: RootSplit.marker h.s.base a.n}
  let y := {u with todo := .stmt trimPosition :: .stmt routeTail :: .stmt Stages.lineTail :: Stages.marker h.s.base a.n}
  have openF : step lexerS3 t = .next x := by
    have law := step_seq lexerS3 {t with todo := .stmt RootSplit.lineTail :: RootSplit.marker h.s.base a.n} RootPhysical.trimPosition RootPhysical.routeTail
    change step lexerS3 {t with todo := restF} = .next x at law
    rw [Split.restore_todo tailF] at law
    exact law
  have openV : step shapeProgram u = .next y := by
    have law := step_seq shapeProgram {u with todo := .stmt Stages.lineTail :: Stages.marker h.s.base a.n} trimPosition routeTail
    change step shapeProgram {u with todo := restV} = .next y at law
    rw [Split.restore_todo tailV] at law
    exact law
  have prefixF := beforeF.trans (Split.Path.todoStep a after.1.2.1 openF)
  have prefixV := beforeV.trans ⟨1,.single openV,.refl _ _⟩
  obtain ⟨finalF,finalV,rest,⟨last⟩,aligned⟩ := tail h x y physical inv inside lower upper advanced
    (RootPhysical.ready_stable _ _ after) prefixF
    (halfF.effect.memory.trans (by obtain ⟨_,_,_,_,_,_,effect⟩ := admitted; exact effect.1.2.1))
    (halfF.effect.initialized.trans (by obtain ⟨_,_,_,_,_,_,effect⟩ := admitted; exact effect.1.2.2.1))
    (pair_todo pairAfter _ _) inputsAfter rfl rfl
  have steps := sourceHeader.steps.trans (sourceSplit.steps.trans (halfSource.steps.trans ((Steps.single openF).trans rest.steps)))
  exact ⟨finalF,finalV,⟨⟨_,by omega,steps,prefixV.trans last⟩⟩,aligned⟩

#print axioms physical_of_tail
end S4Shape.V2.RootJoint.Physical
