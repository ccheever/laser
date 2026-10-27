import SInline.RootPhysicalTail
import SInline.RootHeader
import SInline.RootPhysicalCode

-- @ref LLP 0002.003#118-s4-the-route — close the complete actual physical-line stage through reused joint checkpoints and a positive frozen execution chunk.
namespace SInline.RootNormal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Physical
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

theorem physical_of_tail (a : EntryInput) (tail : TailReplay a) (previous : Option (List Nat))
    (c d : Config) (facts : RootCheckpoints.Facts a (.header previous) c d)
    (unequal : c.frame.read c.state "s@5117.base" ≠ c.frame.read c.state "n@4773") :
    ∃ t u, Nonempty (RootCheckpoints.Chunk a c d t u) ∧ RootCheckpoints.To a Stages.PhysicalExit t u := by
  obtain ⟨h,hc,hprevious,inv⟩ := facts.source
  have pair := facts.pair
  have live := facts.live
  have todoV := facts.todo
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
  let old := RootRelation.shadow a (.header h.previous) d
  have oldPair : Stages.StatePair a (.header h.previous) h.c old :=
    ⟨pair.memory,pair.buffers,Split.live_todo pair.live _,pair.callers,pair.reads,pair.bufferDistinct⟩
  have headerPair : S4Shape.V2.RootProgress.Literal.HeaderPair a h old :=
    ⟨⟨oldPair.live,oldPair.callers,oldPair.buffers,oldPair.reads,oldPair.memory⟩,rfl⟩
  let q := {d with todo := .stmt RootCode.body::RootCode.marker h.s.base a.n}
  have headerSteps : Steps inlineProgram 5 d q := by
    simpa only [inside,ite_true] using RootHeader.admission a h d inv pair live todoV
  have variantHeader : RootPath.Prefix (rootWrites a) d q := ⟨5,headerSteps,.refl _ _⟩
  have sourceHeader := RootPhysical.path_of_read inv.2.2.1 admitted
  have statePair := S4Shape.V2.RootProgress.Literal.pair_after_header a h p old headerPair admitted q.todo
  have paired : Stages.StatePair a (.header h.previous) p (Projection.config S4Shape.V2.shapeRoot.locals.length q) :=
    ⟨statePair.memory,statePair.descriptors,Projection.root_live q (Split.live_todo live _),statePair.callers,
      statePair.reads,pair.bufferDistinct⟩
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
  let restV := Task.stmt (.seq trimPosition routeTail) :: .stmt RootCode.lineTail :: RootCode.marker h.s.base a.n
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
  have splitV : Steps inlineProgram 2 q {v with todo := .stmt firstHalf :: v.todo} := by
    change Steps inlineProgram 2 {d with todo := .stmt RootCode.body::RootCode.marker h.s.base a.n} _
    rw [RootPhysicalCode.body_shape,RootPhysicalCode.front_shape]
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
  obtain ⟨t,u,physical,halfF,halfV,lower,upper,advanced,after,pairAfter,inputsAfter⟩  := RootFirstHalf.first_half a h.s h.count f v
    ready (pair_todo paired _ _) (Split.live_todo live _) inv.1.2.2.2.1 inside
  have halfSource := halfF.path current.2.1
  have beforeF := sourceHeader.trans (sourceSplit.trans halfSource)
  have beforeV := variantHeader.trans ((⟨2,splitV,.refl _ _⟩ : RootPath.Prefix (rootWrites a) _ _).trans halfV.prefix)
  have tailF : t.todo = restF := by cases halfF.checked.segment <;> assumption
  have tailV : u.todo = restV := by cases halfV.checked.segment <;> assumption
  let x := {t with todo := .stmt RootPhysical.trimPosition :: .stmt RootPhysical.routeTail :: .stmt RootSplit.lineTail :: RootSplit.marker h.s.base a.n}
  let y := {u with todo := .stmt trimPosition :: .stmt routeTail :: .stmt RootCode.lineTail :: RootCode.marker h.s.base a.n}
  have openF : step lexerS3 t = .next x := by
    have law := step_seq lexerS3 {t with todo := .stmt RootSplit.lineTail :: RootSplit.marker h.s.base a.n} RootPhysical.trimPosition RootPhysical.routeTail
    change step lexerS3 {t with todo := restF} = .next x at law
    rw [Split.restore_todo tailF] at law
    exact law
  have openV : step inlineProgram u = .next y := by
    have law := step_seq inlineProgram {u with todo := .stmt RootCode.lineTail :: RootCode.marker h.s.base a.n} trimPosition routeTail
    change step inlineProgram {u with todo := restV} = .next y at law
    rw [Split.restore_todo tailV] at law
    exact law
  have prefixF := beforeF.trans (Split.Path.todoStep a after.1.2.1 openF)
  have prefixV := beforeV.trans ⟨1,.single openV,.refl _ _⟩
  obtain ⟨finalF,finalV,rest,⟨last⟩,aligned⟩ := tail h x y physical inv inside lower upper advanced
    (RootPhysical.ready_stable _ _ after) prefixF
    (halfF.effect.memory.trans (by obtain ⟨_,_,_,_,_,_,effect⟩ := admitted; exact effect.1.2.1))
    (halfF.effect.initialized.trans (by obtain ⟨_,_,_,_,_,_,effect⟩ := admitted; exact effect.1.2.2.1))
    (pair_todo pairAfter _ _)
    (Split.live_todo (RootPhysical.alloc_live (Split.live_todo live _) halfV.frame halfV.callers halfV.effect) _)
    inputsAfter rfl rfl
  have steps := sourceHeader.steps.trans (sourceSplit.steps.trans (halfSource.steps.trans ((Steps.single openF).trans rest.steps)))
  exact ⟨finalF,finalV,⟨⟨_,by omega,steps,prefixV.trans last⟩⟩,aligned⟩


 theorem physical (a : EntryInput) (previous : Option (List Nat)) (c d : Config)
    (facts : RootCheckpoints.Facts a (.header previous) c d)
    (unequal : c.frame.read c.state "s@5117.base" ≠ c.frame.read c.state "n@4773") :
    ∃ t u, Nonempty (RootCheckpoints.Chunk a c d t u) ∧ RootCheckpoints.To a Stages.PhysicalExit t u :=
   physical_of_tail a (tail_of_blank (blank_replay a)) previous c d facts unequal

#print axioms physical
end SInline.RootNormal
