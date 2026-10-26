import S4Shape.V2.Prep.RootEofAdmission
import S4Shape.V2.Prep.RootEofBodyCoverage

-- @ref LLP 0002.003#118-s4-the-route — cover every actual EOF dedent call by its S3 remaining-debt iteration, sharing the real execution and allocator epoch.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules RootSplit RootSplit.Eof
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 5000000
set_option maxRecDepth 32768

def RootEofBodyOrigin (a : EntryInput) (initial c : Config) : Prop :=
  ∃ point s count consumed i prior tail,
    Steps lexerS3 prior initial point ∧ point.frame = initial.frame ∧
    Eof.Ready a point s count consumed (count-i+1) ∧ Inputs point (loopEnv a s count consumed i) ∧
    s.nref = 0 ∧ 1 ≤ i ∧ i < count ∧ point.todo = .stmt loopBody :: tail ∧
    NoAllocationSourcePrefix point c

def RootEofLoopCovered (a : EntryInput) (initial : Config) (total : Nat) : Prop :=
  ∀ c k, Steps lexerS3 k initial c → k < total → c.frame = initial.frame → c.callers = [] →
    ∀ dst args site rest, c.todo = .stmt (.call dst "emit" args site) :: rest → RootEofBodyOrigin a initial c

theorem RootEofBodyOrigin.prefix (prefix_ : Steps lexerS3 n initial middle)
    (frame : middle.frame = initial.frame) (origin : RootEofBodyOrigin a middle c) : RootEofBodyOrigin a initial c := by
  obtain ⟨point,s,count,consumed,i,prior,tail,path,same,ready,reads,enabled,lower,inside,todo,epoch⟩ := origin
  exact ⟨point,s,count,consumed,i,_,tail,prefix_.trans path,same.trans frame,ready,reads,enabled,lower,inside,todo,epoch⟩

theorem root_eof_loop_covered (a : EntryInput) (remaining : Nat) :
    ∀ (c : Config) (s : LexState) (count consumed i : Nat) (previous : Option (List Nat)),
      count-i = remaining → Eof.Ready a c s count consumed (count-i+1) →
      Inputs c (loopEnv a s count consumed i) → s.nref = 0 → 1 ≤ i → i ≤ count →
      (previous = none ∨ ∃ old, previous = some [old] ∧ 9007199254740991-i < old) →
      OldActivation lexerS3 c.frame limit → limit ≤ c.state.nextCell →
      ∃ t n, Steps lexerS3 n {c with todo := .loopHead loopPrep loopTest loopAnn loopBody previous :: c.todo} t ∧
        RootEofLoopCovered a {c with todo := .loopHead loopPrep loopTest loopAnn loopBody previous :: c.todo} n ∧
        Eof.Ready a t (emitted s (count-i)) count consumed 1 ∧
        Inputs t (loopEnv a (emitted s (count-i)) count consumed count) ∧ t.todo = c.todo ∧ t.frame = c.frame := by
  induction remaining with
  | zero =>
    intro c s count consumed i previous remaining ready reads enabled lower upper decrease old bound
    have eq : i = count := by omega
    obtain ⟨t,path,tReady,tReads,todo,epoch⟩ := root_eof_admission a c s count consumed i (count-i+1)
      previous ready reads lower upper decrease
    refine ⟨t,path.count,path.steps,?_,?_,?_,?_,path.effect.1⟩
    · intro current k reached before same callers dst args site rest pending
      exact False.elim (no_emit_inside_no_allocation path.steps epoch reached before pending)
    · simpa [remaining,emitted] using tReady
    · simpa [remaining,eq,emitted] using tReads
    · simpa [eq] using todo
  | succ remaining ih =>
    intro c s count consumed i previous remainingEq ready reads enabled lower upper decrease old bound
    have inside : i < count := by omega
    obtain ⟨p,admitted,pReady,pReads,pTodo,epoch⟩ := root_eof_admission a c s count consumed i (count-i+1)
      previous ready reads lower upper decrease
    let marker := Task.loopNext loopPrep loopTest loopAnn loopBody [9007199254740991-i]
    have bodyTodo : p.todo = .stmt loopBody :: marker :: c.todo := by simpa [inside,marker] using pTodo
    have pFrame : p.frame = c.frame := admitted.effect.1
    have pOld : OldActivation lexerS3 p.frame limit := by simpa only [pFrame] using old
    have pBound : limit ≤ p.state.nextCell := by
      have counter := steps_nextCell_mono admitted.steps
      change c.state.nextCell ≤ p.state.nextCell at counter
      exact Nat.le_trans bound counter
    obtain ⟨q,bodyN,bodyPath,qReady,qReads,qTodo,qFrame,bodyCover⟩ := root_eof_body_cover pReady pReads
      enabled lower inside pOld pBound marker c.todo (by intros; simp [marker])
    have bodyPath' : Steps lexerS3 bodyN p q := by rwa [Split.restore_todo bodyTodo] at bodyPath
    have nextStep : step lexerS3 q = .next {q with todo := (Task.loopHead loopPrep loopTest loopAnn loopBody (some [9007199254740991-i]) :: c.todo)} := by
      have step := CoreRules.step_loopNext lexerS3 {q with todo := c.todo}
        (prep := loopPrep) (cond := loopTest) (ann := loopAnn) (body := loopBody) (rank := [9007199254740991-i])
      rwa [Split.restore_todo qTodo] at step
    have newReady : Eof.Ready a {q with todo := c.todo} (emitted s 1) count consumed (count-(i+1)+1) := by
      have eq : count-i = count-(i+1)+1 := by omega
      simpa only [eq] using qReady.todo c.todo
    have lowerRank : 9007199254740991-(i+1) < 9007199254740991-i := by
      have slots := ready.stack.2.1
      omega
    have beforeRest := admitted.steps.trans (bodyPath'.trans (Steps.single nextStep))
    have qOld : OldActivation lexerS3 q.frame limit := by simpa only [qFrame,pFrame] using old
    have qBound : limit ≤ q.state.nextCell := by
      have counter := steps_nextCell_mono beforeRest
      change c.state.nextCell ≤ q.state.nextCell at counter
      exact Nat.le_trans bound counter
    obtain ⟨t,restN,restPath,restCover,tReady,tReads,tTodo,tFrame⟩ := ih {q with todo := c.todo}
      (emitted s 1) count consumed (i+1) (some [9007199254740991-i]) (by omega) newReady qReads enabled
      (by omega) (by omega) (Or.inr ⟨_,rfl,lowerRank⟩) qOld
      qBound
    have stateEq : emitted (emitted s 1) (count-(i+1)) = emitted s (count-i) := by
      have arithmetic : s.ntok+1+(count-(i+1)) = s.ntok+(count-i) := by omega
      simp only [emitted,arithmetic]
    refine ⟨t,admitted.count+(bodyN+(1+restN)),?_,?_,?_,?_,tTodo,tFrame.trans (qFrame.trans pFrame)⟩
    · exact admitted.steps.trans (bodyPath'.trans ((Steps.single nextStep).trans restPath))
    · intro current k reached before same callers dst args site tail pending
      by_cases early : k < admitted.count
      · exact False.elim (no_emit_inside_no_allocation admitted.steps epoch reached early pending)
      · have afterAdmission := cancel_prefix admitted.steps reached (by omega)
        by_cases inBody : k-admitted.count < bodyN
        · have bodyReached : Steps lexerS3 (k-admitted.count) {p with todo := .stmt loopBody :: marker :: c.todo} current := by
            rw [Split.restore_todo bodyTodo]
            exact afterAdmission
          have noAllocation := bodyCover current _ bodyReached inBody (same.trans pFrame.symm) callers _ _ _ _ pending
          exact ⟨p,s,count,consumed,i,admitted.count,marker :: c.todo,admitted.steps,pFrame,pReady,pReads,
            enabled,lower,inside,bodyTodo,by simpa only [Split.restore_todo bodyTodo] using noAllocation⟩
        · have afterBody := cancel_prefix bodyPath' afterAdmission (by omega)
          by_cases atBack : k-admitted.count-bodyN = 0
          · have equal : q = current := steps_zero_endpoints (by simpa only [atBack] using afterBody)
            have todo := equal ▸ qTodo
            have heads := (List.cons.inj (pending.symm.trans todo)).1
            simp only [marker] at heads
            cases heads
          · have afterBack := cancel_prefix (Steps.single nextStep) afterBody (by omega)
            have currentFrame : current.frame = q.frame := same.trans (qFrame.trans pFrame).symm
            have origin := restCover current _ afterBack (by omega) currentFrame callers _ _ _ _ pending
            exact origin.prefix beforeRest (qFrame.trans pFrame)
    · simpa only [stateEq] using tReady
    · simpa only [stateEq] using tReads

#print axioms root_eof_loop_covered
end S4Shape.Callee
