import Validator.Showcase.LexerCore.RootPhysical.Indent

/-!
[inferred] Assemble the exact frozen sequence grouping. Only the blank/comment
edge exits early; the nonblank edge stops before the snapshot/indentation tail.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — independent physical-line composition.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootPhysical
open Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 3000000
set_option backward.isDefEq.respectTransparency false

def firstHalf : Stmt := .seq lineInit (.seq (.seq physicalLoop nextSetup) callSetup)
def trimPosition : Stmt := .seq (.seq trimCall endSetup) posSetup
def routeTail : Stmt := .seq (.seq tabSetup (.seq spaceLoop blankBranch)) indentSetup

theorem physical_front_shape : RootSplit.left RootSplit.body = .seq firstHalf (.seq trimPosition routeTail) := rfl

private theorem next_bounds (bound : physical ≤ a.n) :
    physical ≤ nextValue a physical ∧ nextValue a physical ≤ a.n := by
  unfold nextValue
  split <;> omega

private theorem first_half_checked (a : EntryInput) (c : Config) (s : LexState) (count : Nat)
    (ready : Ready a s count [] c) (line : s.line ≤ s.base) (inside : s.base < a.n) :
    ∃ t physical, SegmentRun a firstHalf c .normal t ∧
      s.base ≤ physical ∧ physical ≤ a.n ∧ s.base < nextValue a physical ∧
      Ready a (raised s) count [("next@5638",u64 (nextValue a physical)),
        ("$callArgument67",u64 s.base),("$callArgument68",u64 physical)] t := by
  let remaining : Stmt := .seq (.seq physicalLoop nextSetup) callSetup
  obtain ⟨m,lineRun,mReady⟩ := line_initialization a s count line inside
    {c with todo := .stmt remaining :: c.todo} (ready_stable _ _ ready)
  obtain ⟨p,physicalRun,physical,lower,upper,advance,pReady⟩ := physical_stage a (raised s) count inside
    {m with todo := .stmt nextSetup :: .stmt callSetup :: c.todo} (ready_stable _ _ mReady)
  obtain ⟨q,nextRun,qReady⟩ := next_setup a (raised s) count physical upper
    {p with todo := .stmt callSetup :: c.todo} (ready_stable _ _ pReady)
  obtain ⟨t,callRun,tReady⟩ := call_setup a (raised s) count physical
    {q with todo := c.todo} (ready_stable _ _ qReady)
  exact ⟨t,physical,lineRun.seq ((physicalRun.seq nextRun).seq callRun),lower,upper,advance,tReady⟩

private theorem trim_position_checked (a : EntryInput) (helpers : HelperSummaries a) (c : Config)
    (s : LexState) (count physical : Nat) (ordered : s.base ≤ physical) (bound : physical ≤ a.n)
    (ready : Ready a s count [("next@5638",u64 (nextValue a physical)),("$callArgument67",u64 s.base),
      ("$callArgument68",u64 physical)] c) :
    ∃ t finish, SegmentRun a trimPosition c .normal t ∧ s.base ≤ finish ∧ finish ≤ physical ∧
      Ready a s count [("next@5638",u64 (nextValue a physical)),("end@5725",u64 finish),
        ("pos@5780",u64 s.base),("$initializer72",.bool false)] t := by
  obtain ⟨m,trimRun,finish,lower,upper,mReady⟩ := trim_stage a helpers s count physical ordered bound
    {c with todo := .stmt endSetup :: .stmt posSetup :: c.todo} (ready_stable _ _ ready)
  obtain ⟨p,endRun,pReady⟩ := end_setup a s count (nextValue a physical) finish
    {m with todo := .stmt posSetup :: c.todo} (ready_stable _ _ mReady)
  obtain ⟨t,posRun,tReady⟩ := pos_setup a s count (nextValue a physical) finish
    {p with todo := c.todo} (ready_stable _ _ pReady)
  exact ⟨t,finish,(trimRun.seq endRun).seq posRun,lower,upper,tReady⟩

def Routed (a : EntryInput) (s : LexState) (count finish next : Nat) (exit_ : ControlExit) (t : Config) : Prop :=
  (exit_ = .continueLoop ∧ Ready a {s with base := next} count [] t) ∨
  (exit_ = .normal ∧ ∃ pos tab, s.base ≤ pos ∧ pos < finish ∧
    spaceByte (byteAt a t.state.mem pos) = false ∧
    ¬(byteAt a t.state.mem pos = 47 ∧ byteAt a t.state.mem (pos+1) = 47) ∧
    Ready a s count (("$initializer112",u64 (pos-s.base))::lineLocals pos finish next tab) t)

private theorem tail_checked (a : EntryInput) (helpers : HelperSummaries a) (c : Config)
    (s : LexState) (count finish next : Nat) (ordered : s.base ≤ finish)
    (bound : finish ≤ a.n) (nextBound : next ≤ a.n)
    (ready : Ready a s count [("next@5638",u64 next),("end@5725",u64 finish),
      ("pos@5780",u64 s.base),("$initializer72",.bool false)] c) :
    ∃ t exit_, SegmentRun a routeTail c exit_ t ∧ Routed a s count finish next exit_ t := by
  obtain ⟨m,tabRun,mReady⟩ := tab_setup a s count next finish
    {c with todo := .stmt (.seq spaceLoop blankBranch) :: .stmt indentSetup :: c.todo}
    (ready_stable _ _ ready)
  obtain ⟨p,spaceRun,pos,tab,lower,upper,stopped,pReady⟩ := space_stage a s count next finish ordered bound
    {m with todo := .stmt blankBranch :: .stmt indentSetup :: c.todo} (ready_stable _ _ mReady)
  obtain ⟨q,b,blankRun,qReady,nonblank⟩ := blank_branch_checked a helpers
    {p with todo := .stmt indentSetup :: c.todo} s count pos finish next tab
    (ready_stable _ _ pReady) upper bound nextBound
  cases hb : b
  · have blankRun' : SegmentRun a blankBranch {p with todo := .stmt indentSetup :: c.todo} .normal q := by
      simpa [hb] using blankRun
    have qReady' : Ready a s count (lineLocals pos finish next tab) q := by simpa [hb] using qReady
    have facts := nonblank hb
    obtain ⟨t,indentRun,tReady⟩ := indent_setup a s count pos finish next tab lower (by omega)
      {q with todo := c.todo} (ready_stable _ _ qReady')
    have routedRun : SegmentRun a (.seq tabSetup (.seq spaceLoop blankBranch))
        {c with todo := .stmt indentSetup :: c.todo} .normal q := tabRun.seq (spaceRun.seq blankRun')
    have finalMem : t.state.mem = p.state.mem := indentRun.effect.memory.trans blankRun'.effect.memory
    have white : spaceByte (byteAt a p.state.mem pos) = false := by
      rcases stopped with empty | white
      · omega
      · exact white
    refine ⟨t,.normal,routedRun.seq indentRun,Or.inr ⟨rfl,pos,tab,lower,facts.1,?_,?_,tReady⟩⟩
    · simpa only [byteAt,finalMem] using white
    · simpa only [byteAt,indentRun.effect.memory] using facts.2
  · have blankRun' : SegmentRun a blankBranch {p with todo := .stmt indentSetup :: c.todo} .continueLoop q := by
      simpa [hb] using blankRun
    have qReady' : Ready a {s with base := next} count (lineLocals pos finish next tab) q := by
      simpa [hb] using qReady
    have routedRun : SegmentRun a (.seq tabSetup (.seq spaceLoop blankBranch))
        {c with todo := .stmt indentSetup :: c.todo} .continueLoop q := tabRun.seq (spaceRun.seq blankRun')
    exact ⟨q,.continueLoop,routedRun.seq_exit (by decide),Or.inl ⟨rfl,ready_forget qReady'⟩⟩

theorem front_checked (a : EntryInput) (helpers : HelperSummaries a) (c : Config)
    (s : LexState) (count : Nat) (ready : Ready a s count [] c)
    (line : s.line ≤ s.base) (inside : s.base < a.n) :
    ∃ t exit_ finish next, SegmentRun a (RootSplit.left RootSplit.body) c exit_ t ∧
      finish ≤ next ∧ next ≤ a.n ∧ s.base < next ∧
      Routed a (raised s) count finish next exit_ t := by
  obtain ⟨m,physical,first,lower,upper,advance,mReady⟩ := first_half_checked a
    {c with todo := .stmt (.seq trimPosition routeTail) :: c.todo} s count
    (ready_stable _ _ ready) line inside
  obtain ⟨p,finish,trim,finishLower,finishUpper,pReady⟩ := trim_position_checked a helpers
    {m with todo := .stmt routeTail :: c.todo} (raised s) count physical lower upper (ready_stable _ _ mReady)
  have nextBounds := next_bounds upper
  obtain ⟨t,exit_,tail,routed⟩ := tail_checked a helpers {p with todo := c.todo} (raised s) count finish
    (nextValue a physical) finishLower (by omega) nextBounds.2 (ready_stable _ _ pReady)
  refine ⟨t,exit_,finish,nextValue a physical,?_,by omega,nextBounds.2,advance,routed⟩
  rw [physical_front_shape]
  exact first.seq (trim.seq tail)

#print axioms front_checked
end Validator.Showcase.FragmentV1.Lexer.RootPhysical
