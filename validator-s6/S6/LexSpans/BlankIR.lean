import S6.LexSpans.Entry
import Validator.Showcase.LexerCore.RootPhysical.BlankChecked

/-!
[inferred] Retain the branch bit selected by S3's actual blank/comment test.
This local strengthening leaves the existing theorem and frozen code unchanged.
-- @ref LLP 0002.003.001#8-the-s6-pilot — identify the root routing discriminator for source pairing.
-/
namespace S6.LexSpans.BlankIR
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic RootPhysical
open RootSplit (Current)
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem base_update_self (s : LexState) : {s with base := s.base} = s := by cases s; rfl

theorem current_base (cur : Current a c s count) (frame : t.frame = c.frame)
    (callers : t.callers = c.callers) (effect : AllocRead Blank.names c.frame c.state t.state)
    (base : Nat) (bound : base ≤ a.n) (readBase : t.frame.read t.state "s@5117.base" = .ok (u64 base)) :
    Current a t {s with base := base} count := by
  rcases cur with ⟨buf,live,scope,bounded,reads,tokens,refs⟩
  have bounded' : ({s with base := base} : LexState).Bounded a := by
    rcases bounded with ⟨tok,nref,depth,line,oldBase,seen,first,second⟩
    exact ⟨tok,nref,depth,line,bound,seen,first,second⟩
  refine ⟨root_buffers_same buf frame effect.memory effect.initialized,alloc_live live frame callers effect,
    callers.trans scope,bounded',?_,tokenPrefix_of_same_bytes tokens effect.memory effect.initialized,
    refusal_same refs effect.memory effect.initialized⟩
  intro nv member
  simp only [LexState.values,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) | (rfl | rfl | rfl)
  all_goals first
    | exact readBase
    | (rw [frame,effect.params _ (by simp [Blank.names])]; exact reads _ (by simp [LexState.values]))

theorem nonblank (ordered : pos ≤ finish) (stopped : Blank.flag a m pos finish = false) :
    pos < finish ∧ ¬(byteAt a m pos = 47 ∧ byteAt a m (pos+1) = 47) := by
  have unequal : pos ≠ finish := by
    intro eq
    simp [Blank.flag,eq] at stopped
  refine ⟨by omega,?_⟩
  rintro ⟨slash,nextSlash⟩
  have first : m (a.source+BitVec.ofNat 64 pos) = 47#8 := BitVec.eq_of_toNat_eq slash
  have second : m (a.source+BitVec.ofNat 64 (pos+1)) = 47#8 := BitVec.eq_of_toNat_eq nextSlash
  simp [Blank.flag,first,second] at stopped

theorem blank_branch_exact (a : EntryInput) (helpers : HelperSummaries a) (c : Config)
    (s : LexState) (count pos finish next : Nat) (tab : Bool)
    (ready : Ready a s count (lineLocals pos finish next tab) c)
    (ordered : pos ≤ finish) (bound : finish ≤ a.n) (nextBound : next ≤ a.n) :
    ∃ t flag, SegmentRun a blankBranch c (if flag then .continueLoop else .normal) t ∧
      Ready a (if flag then {s with base := next} else s) count (lineLocals pos finish next tab) t ∧
      (flag = false → pos < finish ∧
        ¬(byteAt a t.state.mem pos = 47 ∧ byteAt a t.state.mem (pos+1) = 47)) ∧
      flag = Blank.flag a c.state.mem pos finish := by
  have live := ready.1.2.1
  have src := root_source ready.1.1
  let known : Env := [("pos@5780",u64 pos),("end@5725",u64 finish),
    ("next@5638",u64 next),("s@5117.base",u64 s.base)]
  have inputs : Inputs c known := by
    intro nv member
    simp only [known,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl
    · exact ready.2 _ (by simp [lineLocals])
    · exact ready.2 _ (by simp [lineLocals])
    · exact ready.2 _ (by simp [lineLocals])
    · exact ready.1.2.2.2.2.1 _ (by simp [LexState.values])
  obtain ⟨after,executed,baseRead⟩ := Blank.branch_exec a c.state.mem known s.base pos finish next
    src.1.1.1 ordered bound (by rfl) (by rfl) (by rfl) (by rfl)
  have viewLive : LiveFrame LaserFragment.fn_935 (view c.frame c.state) := by
    have scope := ready.1.2.2.1
    cases c with
    | mk state frame todo callers =>
      cases scope
      exact Split.live_todo live []
  have inv : RootReadInv a c.state.mem c.frame c.state := ⟨src,viewLive,rfl⟩
  obtain ⟨t,checked,frame,effect,agree,stack⟩ := root_exec_sound a helpers c.state.mem Blank.names (by decide)
    blankBranch c known after (if Blank.flag a c.state.mem pos finish then .continueLoop else .normal)
    (agrees_of_inputs inputs) inv ready.1.2.2.1 executed
  let b := Blank.flag a c.state.mem pos finish
  change Checked lexerS3 a blankBranch c (if b then Flow.continueLoop else Flow.normal).exit
    (if b then Flow.continueLoop else Flow.normal).values t at checked
  change ExitStack (if b then .continueLoop else .normal) c t at stack
  have callers : t.callers = c.callers := by
    cases hb : b <;> simp [hb,Flow.exit,Flow.values] at checked <;> cases checked.segment <;> assumption
  have checked' : Checked lexerS3 a blankBranch c (if b then .continueLoop else .normal) [] t := by
    cases hb : b <;> simpa [hb,Flow.exit,Flow.values] using checked
  have stack' : ∀ mode, loopExit mode t.todo = loopExit mode c.todo := by
    cases hb : b
    · have normal : Checked lexerS3 a blankBranch c .normal [] t := by simpa [hb] using checked'
      intro mode
      cases normal.segment with | normal _ rest _ => rw [rest]
    · simpa [hb,ExitStack] using stack
  have run : SegmentRun a blankBranch c (if b then .continueLoop else .normal) t :=
    ⟨checked',frame,callers,alloc_restrict effect (by simp [Blank.names]),stack'⟩
  have newBaseBound : (if b then next else s.base) ≤ a.n := by
    split
    · exact nextBound
    · exact ready.1.2.2.2.1.2.2.2.2.1
  have current := current_base ready.1 frame callers effect (if b then next else s.base) newBaseBound
    (agree _ _ baseRead)
  have current' : Current a t (if b then {s with base := next} else s) count := by
    cases hb : b <;> simpa [hb] using current
  have extra := alloc_inputs ready.2 frame effect (by simp [lineLocals,Blank.names])
  refine ⟨t,b,run,⟨current',extra⟩,?_,rfl⟩
  intro stopped
  have result := nonblank ordered stopped
  simpa only [byteAt,effect.memory] using result

#print axioms blank_branch_exact
end S6.LexSpans.BlankIR
