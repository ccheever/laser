import SInline.RootBlankPair
import SInline.RootCheckpoints

-- @ref LLP 0002.003#118-s4-the-route — close both actual physical destinations using the existing source-stage and StatePair witnesses.
namespace SInline.RootNormal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Physical
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

 def BlankReplay (a : EntryInput) : Prop := ∀ (h : RootSplit.Head) c d physical finish pos tab,
   RootSplit.HeaderInv a h → h.s.base < a.n → h.s.base ≤ finish → finish ≤ physical → physical ≤ a.n →
   h.s.base < RootPhysical.nextValue a physical → h.s.base ≤ pos → pos ≤ finish →
   (pos = finish ∨ spaceByte (byteAt a c.state.mem pos) = false) →
   Ready a (RootPhysical.raised h.s) h.count h.previous
     (RootPhysical.lineLocals pos finish (RootPhysical.nextValue a physical) tab)
     (RootPhysical.lineLocals pos finish (RootPhysical.nextValue a physical) tab) c d →
   RootSplit.Path a h.c c → c.state.mem = h.c.state.mem → c.state.initialized = h.c.state.initialized →
   c.todo = .stmt RootPhysical.blankBranch:: .stmt RootPhysical.indentSetup:: .stmt RootSplit.lineTail::RootSplit.marker h.s.base a.n →
   d.todo = .stmt blankBranch:: .stmt indentSetup:: .stmt RootCode.lineTail::RootCode.marker h.s.base a.n →
   ∃ t u, RootSplit.Path a c t ∧ Nonempty (RootPath.Prefix (rootWrites a) d u) ∧ RootCheckpoints.To a Stages.PhysicalExit t u

theorem indent_normal (ordered : s.base ≤ pos) (bound : pos ≤ a.n) :
    Normal a RootPhysical.indentSetup indentSetup
      (Ready a s count previous (RootPhysical.lineLocals pos finish next tab) (RootPhysical.lineLocals pos finish next tab))
      (Ready a s count previous (("$initializer112",u64 (pos-s.base))::RootPhysical.lineLocals pos finish next tab)
        (RootPhysical.lineLocals pos finish next tab)) := by
  intro c d h
  have hn : a.n ≤ 16777214 := h.1.1.1.1.1.1
  refine scalar (RootPhysical.indent_setup a s count pos finish next tab ordered bound)
    (output := RootPhysical.lineLocals pos finish next tab ++ RootPhysical.env a s count) ?_ ?_ c d h
  · exact indent_exec _ _ s.base pos ordered (by omega)
      (by simp [RootPhysical.lineLocals,RootPhysical.env,LexState.values,Symbolic.read,Option.toExcept])
      (by simp [RootPhysical.lineLocals,Symbolic.read,Option.toExcept])
  · simp [RootPhysical.lineLocals,RootPhysical.env,LexState.values,Symbolic.read,Option.toExcept]


private theorem next_bounds (bound : physical ≤ a.n) :
    physical ≤ RootPhysical.nextValue a physical ∧ RootPhysical.nextValue a physical ≤ a.n := by
  unfold RootPhysical.nextValue
  split <;> omega

theorem blank_replay (a : EntryInput) : BlankReplay a := by
  intro h c d physical finish pos tab inv inside finishLower finishUpper upper advanced lower ordered stopped ready reached memory initialized todoF todoV
  let next := RootPhysical.nextValue a physical
  have nextBound : next ≤ a.n := (next_bounds upper).2
  have finishNext : finish ≤ next := by have := (next_bounds upper).1; omega
  let restF := Task.stmt RootSplit.lineTail :: RootSplit.marker h.s.base a.n
  let restV := Task.stmt RootCode.lineTail :: RootCode.marker h.s.base a.n
  let cf := {c with todo := .stmt RootPhysical.indentSetup :: restF}
  let dv := {d with todo := .stmt indentSetup :: restV}
  obtain ⟨p,q,branchF,branchV,after,stackV⟩ := RootBlank.branch_pair a (RootPhysical.raised h.s) h.count pos finish next tab cf dv
    (ready_stable _ _ _ _ ready) ordered (Nat.le_trans finishUpper upper) nextBound
  let b := RootPhysical.Blank.flag a c.state.mem pos finish
  have pathF : RootSplit.Path a c p := by
    have path := branchF.path (Split.live_todo ready.1.1.2.1 cf.todo)
    change RootSplit.Path a {c with todo := .stmt RootPhysical.blankBranch :: .stmt RootPhysical.indentSetup :: restF} p at path
    rw [Split.restore_todo todoF] at path
    exact path
  have pathV : RootPath.Prefix (rootWrites a) d q := by
    have path := branchV.prefix
    change RootPath.Prefix (rootWrites a) {d with todo := .stmt blankBranch :: .stmt indentSetup :: restV} q at path
    rw [Split.restore_todo todoV] at path
    exact path
  cases hb : b
  · have runF : RootPhysical.SegmentRun a RootPhysical.blankBranch cf .normal p := by simpa [b,hb,cf] using branchF
    have runV : RootRun.Run a blankBranch dv .normal q := by simpa [b,hb,cf] using branchV
    have after' : Ready a (RootPhysical.raised h.s) h.count h.previous (RootPhysical.lineLocals pos finish next tab)
        (RootPhysical.lineLocals pos finish next tab) p q := by simpa [b,hb,cf] using after
    have pTodo : p.todo = .stmt RootPhysical.indentSetup :: restF := by cases runF.checked.segment <;> assumption
    have qTodo : q.todo = .stmt indentSetup :: restV := by cases runV.checked.segment <;> assumption
    obtain ⟨t,u,indentF,indentV,ended⟩ := indent_normal (s := RootPhysical.raised h.s) (count := h.count) (finish := finish) (next := next) (tab := tab)
      lower (Nat.le_trans ordered (Nat.le_trans finishUpper upper))
      {p with todo := restF} {q with todo := restV} (ready_stable _ _ _ _ after')
    have lastF : RootSplit.Path a p t := by
      have path := indentF.path (Split.live_todo after'.1.1.2.1 restF)
      rw [Split.restore_todo pTodo] at path
      exact path
    have lastV : RootPath.Prefix (rootWrites a) q u := by
      have path := indentV.prefix
      rw [Split.restore_todo qTodo] at path
      exact path
    have mem : t.state.mem = c.state.mem := indentF.effect.memory.trans runF.effect.memory
    have init : t.state.initialized = c.state.initialized := indentF.effect.initialized.trans runF.effect.initialized
    have nonempty : pos < finish := by
      by_cases equal : pos = finish
      · simp [b,RootPhysical.Blank.flag,equal] at hb
      · omega
    have noncomment : ¬(byteAt a t.state.mem pos = 47 ∧ byteAt a t.state.mem (pos+1) = 47) := by
      rintro ⟨first,second⟩
      have slash : c.state.mem (a.source+BitVec.ofNat 64 pos) = 47#8 := BitVec.eq_of_toNat_eq (by change (c.state.mem (a.source+BitVec.ofNat 64 pos)).toNat = 47; simpa only [byteAt,mem] using first)
      have slashNext : c.state.mem (a.source+BitVec.ofNat 64 (pos+1)) = 47#8 := BitVec.eq_of_toNat_eq (by change (c.state.mem (a.source+BitVec.ofNat 64 (pos+1))).toNat = 47; simpa only [byteAt,mem] using second)
      simp [b,RootPhysical.Blank.flag,slash,slashNext] at hb
    have white : spaceByte (byteAt a t.state.mem pos) = false := by
      rcases stopped with empty | white
      · omega
      · simpa only [byteAt,mem] using white
    have tailF : t.todo = restF := by cases indentF.checked.segment <;> assumption
    have tailV : u.todo = restV := by cases indentV.checked.segment <;> assumption
    let l : RootSplit.Line := ⟨h,pos,finish,next,tab⟩
    have sourceReady : RootSplit.LineReady a t l := by
      refine ⟨⟨inv,inside,lower,nonempty,finishNext,nextBound,advanced,white,noncomment,?_⟩,ended.1.1,?_,?_,tailF⟩
      · intro nv member
        simp only [List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with rfl | rfl | rfl | rfl | rfl <;>
          exact ended.1.2 _ (by simp [RootPhysical.lineLocals,l,RootPhysical.raised])
      · exact RootPhysical.indent_same inv.1.2.2.2.2.2.2.2.2.2.1 (mem.trans memory) (init.trans initialized)
      · intro nv member; rcases List.mem_singleton.mp member with rfl
        exact ended.1.2 _ (by simp [l,RootPhysical.raised])
    have paired : Stages.StatePair a (.lineTail h.s.base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) := by
      refine ⟨ended.2.1.memory,ended.2.1.buffers,ended.2.1.live,ended.2.1.callers,?_,ended.2.1.bufferDistinct⟩
      intro name member
      rcases List.mem_append.mp member with core | line
      · exact ended.2.1.reads name core
      · have declared := RootProjection.stage_names (.lineTail h.s.base) name (List.mem_append_right _ line)
        change t.frame.read t.state name = (Projection.config S4Shape.V2.shapeRoot.locals.length u).frame.read u.state name
        rw [Projection.named_read S4Shape.V2.shapeRoot inlineRoot u root_original_locals ended.2.2.2.shape name declared]
        simp only [Stages.lineNames,List.mem_cons,List.not_mem_nil,or_false] at line
        rcases line with rfl | rfl | rfl | rfl
        · exact (RootPhysical.ready_env ended.1 ("pos@5780",u64 pos) (by simp [RootPhysical.lineLocals])).trans
            (ended.2.2.1 ("pos@5780",u64 pos) (by simp [RootPhysical.lineLocals])).symm
        · exact (RootPhysical.ready_env ended.1 ("end@5725",u64 finish) (by simp [RootPhysical.lineLocals])).trans
            (ended.2.2.1 ("end@5725",u64 finish) (by simp [RootPhysical.lineLocals])).symm
        · exact (RootPhysical.ready_env ended.1 ("next@5638",u64 next) (by simp [RootPhysical.lineLocals])).trans
            (ended.2.2.1 ("next@5638",u64 next) (by simp [RootPhysical.lineLocals])).symm
        · exact (RootPhysical.ready_env ended.1 ("tab@5805",.bool tab) (by simp [RootPhysical.lineLocals])).trans
            (ended.2.2.1 ("tab@5805",.bool tab) (by simp [RootPhysical.lineLocals])).symm
    exact ⟨t,u,pathF.trans lastF,⟨pathV.trans lastV⟩,.lineTail h.s.base,trivial,⟨l,rfl,sourceReady⟩,paired,ended.2.2.2,tailV,trivial⟩
  · have runF : RootPhysical.SegmentRun a RootPhysical.blankBranch cf .continueLoop p := by simpa [b,hb,cf] using branchF
    have after' : Ready a (RootPhysical.advanced h.s next) h.count h.previous (RootPhysical.lineLocals pos finish next tab)
        (RootPhysical.lineLocals pos finish next tab) p q := by simpa [b,hb,cf,RootPhysical.advanced] using after
    have pendingF : ∃ rest, p.todo = .stmt .continueLoop :: rest := by cases runF.checked.segment <;> exact ⟨_,by assumption⟩
    have runV : RootRun.Run a blankBranch dv .continueLoop q := by simpa [b,hb,cf] using branchV
    have pendingV : ∃ rest, q.todo = .stmt .continueLoop :: rest := by cases runV.checked.segment <;> exact ⟨_,by assumption⟩
    obtain ⟨tailF,pTodo⟩ := pendingF
    obtain ⟨tailV,qTodo⟩ := pendingV
    let previous := some [a.n-h.s.base]
    let t := {p with todo := RootSplit.headTasks previous}
    let u := {q with todo := RootCode.headTasks previous}
    have exitF : loopExit true tailF = .ok (RootSplit.headTasks previous) := by
      have same := runF.stack true
      rw [pTodo] at same
      exact same
    have exitV : loopExit true tailV = .ok (RootCode.headTasks previous) := by
      have same := stackV true
      rw [qTodo] at same
      exact same
    have stepF : step lexerS3 p = .next t := by
      have law := step_continueLoop lexerS3 {p with todo := tailF} exitF
      rw [Split.restore_todo pTodo] at law
      exact law
    have stepV : step inlineProgram q = .next u := by
      have law := step_continueLoop inlineProgram {q with todo := tailV} exitV
      rw [Split.restore_todo qTodo] at law
      exact law
    have readyT : RootPhysical.Ready a (RootPhysical.advanced h.s next) h.count [] t :=
      RootPhysical.ready_stable _ _ (RootPhysical.ready_forget after'.1)
    have finalPath := pathF.trans (Split.Path.todoStep a after'.1.1.2.1 stepF)
    have root := RootPhysical.blank_invariant inv.1 readyT.1 (runF.effect.memory.trans memory)
      (runF.effect.initialized.trans initialized) advanced nextBound
    let out : RootSplit.Head := ⟨t,RootPhysical.advanced h.s next,h.count,previous⟩
    have outInv : RootSplit.HeaderInv a out := by
      refine ⟨root,RootPhysical.reserve_advance inv.2.1 (by omega),readyT.1.2.1,readyT.1.2.2.1,?_,rfl,
        Or.inr ⟨a.n-h.s.base,rfl,?_⟩⟩
      · intro nv member
        simp only [List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with rfl | rfl | rfl
        · exact readyT.1.2.2.2.2.1 _ (by simp)
        · exact readyT.1.2.2.2.2.1 _ (by simp)
        · exact readyT.2 _ (by simp)
      · change a.n-next < a.n-h.s.base
        omega
    have paired : Stages.StatePair a (.header previous) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) :=
      ⟨after'.2.1.memory,after'.2.1.buffers,Split.live_todo after'.2.1.live _,after'.2.1.callers,
        after'.2.1.reads,after'.2.1.bufferDistinct⟩
    exact ⟨t,u,finalPath,⟨pathV.trans ⟨1,.single stepV,.refl _ _⟩⟩,.header previous,trivial,
      ⟨out,rfl,rfl,outInv⟩,paired,Split.live_todo after'.2.2.2 _,rfl,trivial⟩


#print axioms blank_replay
end SInline.RootNormal
