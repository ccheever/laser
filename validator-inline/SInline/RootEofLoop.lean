import SInline.RootEofAdmission

-- @ref LLP 0002.003#118-s4-the-route — replay the literal and frozen EOF range loops by remaining-iteration induction.
namespace SInline.RootEofLoop
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape S4Shape.V2.RootMemory RootSplit RootPairedBlocks RootEofScalar
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem finish (a : EntryInput) (remaining : Nat) :
    ∀ (c d : Config) (s : LexState) (count consumed i : Nat) (previous : Option (List Nat)),
      count-i = remaining → LoopPair a s count consumed (count-i+1) i c d →
      s.nref = 0 → 1 ≤ i → i ≤ count → count ≤ 5793 →
      (previous = none ∨ ∃ old, previous = some [old] ∧ 9007199254740991-i < old) →
      ∃ t u,
        Nonempty (FrozenEmit.SourcePrefix (rootWrites a)
          {c with todo := .loopHead Eof.loopPrep Eof.loopTest Eof.loopAnn Eof.loopBody previous :: c.todo} t) ∧
        Nonempty (RootPath.Prefix (rootWrites a)
          {d with todo := .loopHead RootEofCode.loopPrep RootEofCode.loopTest RootEofCode.loopAnn RootEofCode.loopBody previous :: d.todo} u) ∧
        LoopPair a (Eof.emitted s (count-i)) count consumed 1 count t u ∧ t.todo = c.todo ∧ u.todo = d.todo := by
  induction remaining with
  | zero =>
    intro c d s count consumed i previous remaining h enabled lower upper slots decrease
    obtain ⟨t,u,pathF,pathV,after,tailF,tailV⟩ := RootEofAdmission.replay a s count consumed (count-i+1) i
      previous lower upper slots decrease c d h
    have equal : i = count := by omega
    exact ⟨t,u,pathF,pathV,by simpa [remaining,equal,Eof.emitted] using after,
      by simpa [equal] using tailF,by simpa [equal] using tailV⟩
  | succ remaining ih =>
    intro c d s count consumed i previous remainingEq h enabled lower upper slots decrease
    have inside : i < count := by omega
    obtain ⟨p,q,⟨admittedF⟩,⟨admittedV⟩,admitted,pTodo,qTodo⟩ := RootEofAdmission.replay a s count consumed (count-i+1) i
      previous lower upper slots decrease c d h
    let markerF := Task.loopNext Eof.loopPrep Eof.loopTest Eof.loopAnn Eof.loopBody [9007199254740991-i]
    let markerV := Task.loopNext RootEofCode.loopPrep RootEofCode.loopTest RootEofCode.loopAnn RootEofCode.loopBody [9007199254740991-i]
    have bodyTodoF : p.todo = .stmt Eof.loopBody :: markerF :: c.todo := by simpa [inside,markerF] using pTodo
    have bodyTodoV : q.todo = .stmt RootEofCode.loopBody :: markerV :: d.todo := by simpa [inside,markerV] using qTodo
    obtain ⟨r,v,⟨bodyF⟩,⟨bodyV⟩,after,rTodo,vTodo⟩ := RootEofBody.replay a s count consumed i enabled inside slots
      {p with todo := markerF :: c.todo} {q with todo := markerV :: d.todo} (at_stable p q _ _ admitted)
    have actualBodyF : FrozenEmit.SourcePrefix (rootWrites a) p r := by
      simpa only [Split.restore_todo bodyTodoF] using bodyF
    have actualBodyV : RootPath.Prefix (rootWrites a) q v := by
      simpa only [Split.restore_todo bodyTodoV] using bodyV
    change r.todo = Task.loopNext Eof.loopPrep Eof.loopTest Eof.loopAnn Eof.loopBody [9007199254740991-i] :: c.todo at rTodo
    change v.todo = Task.loopNext RootEofCode.loopPrep RootEofCode.loopTest RootEofCode.loopAnn RootEofCode.loopBody [9007199254740991-i] :: d.todo at vTodo
    have nextF : step lexerS3 r = .next {r with todo :=
        (Task.loopHead Eof.loopPrep Eof.loopTest Eof.loopAnn Eof.loopBody (some [9007199254740991-i]) :: c.todo)} := by
      have law := step_loopNext lexerS3 {r with todo := c.todo}
        (prep := Eof.loopPrep) (cond := Eof.loopTest) (ann := Eof.loopAnn) (body := Eof.loopBody)
        (rank := [9007199254740991-i])
      simpa only [Split.restore_todo rTodo] using law
    have nextV : step inlineProgram v = .next {v with todo :=
        (Task.loopHead RootEofCode.loopPrep RootEofCode.loopTest RootEofCode.loopAnn RootEofCode.loopBody (some [9007199254740991-i]) :: d.todo)} := by
      have law := step_loopNext inlineProgram {v with todo := d.todo}
        (prep := RootEofCode.loopPrep) (cond := RootEofCode.loopTest) (ann := RootEofCode.loopAnn) (body := RootEofCode.loopBody)
        (rank := [9007199254740991-i])
      simpa only [Split.restore_todo vTodo] using law
    obtain ⟨t,u,⟨restF⟩,⟨restV⟩,final,tailF,tailV⟩ := ih
      {r with todo := c.todo} {v with todo := d.todo} (Eof.emitted s 1) count consumed (i+1)
      (some [9007199254740991-i]) (by omega) (at_stable r v _ _ after) enabled (by omega) (by omega) slots
      (Or.inr ⟨_,rfl,by omega⟩)
    have stateEq : Eof.emitted (Eof.emitted s 1) (count-(i+1)) = Eof.emitted s (count-i) := by
      have arithmetic : s.ntok+1+(count-(i+1)) = s.ntok+(count-i) := by omega
      simp only [Eof.emitted,arithmetic]
    exact ⟨t,u,⟨source_trans admittedF (source_trans actualBodyF (source_trans ⟨1,.single nextF,.refl _ _⟩ restF))⟩,
      ⟨admittedV.trans (actualBodyV.trans ((⟨1,.single nextV,.refl _ _⟩ : RootPath.Prefix (rootWrites a) _ _).trans restV))⟩,
      by simpa only [stateEq] using final,tailF,tailV⟩

theorem replay (a : EntryInput) (s : LexState) (count consumed : Nat)
    (enabled : s.nref = 0) (lower : 1 ≤ count) (slots : count ≤ 5793) :
    Block a Eof.dedents RootEofCode.dedents (LoopPair a s count consumed count 1)
      (LoopPair a (Eof.emitted s (count-1)) count consumed 1 count) := by
  intro c d h
  have normalized : LoopPair a s count consumed (count-1+1) 1 c d := by
    simpa only [Nat.sub_add_cancel lower] using h
  obtain ⟨t,u,⟨pathF⟩,⟨pathV⟩,after,tailF,tailV⟩ := finish a (count-1) c d s count consumed 1 none
    rfl normalized enabled (by omega) lower slots (Or.inl rfl)
  have firstF : step lexerS3 {c with todo := .stmt Eof.dedents :: c.todo} =
      .next {c with todo := .loopHead Eof.loopPrep Eof.loopTest Eof.loopAnn Eof.loopBody none :: c.todo} := by
    rw [Eof.dedents_shape]; rfl
  have firstV : step inlineProgram {d with todo := .stmt RootEofCode.dedents :: d.todo} =
      .next {d with todo := .loopHead RootEofCode.loopPrep RootEofCode.loopTest RootEofCode.loopAnn RootEofCode.loopBody none :: d.todo} := by
    rw [RootEofCode.dedents_shape]; rfl
  exact ⟨t,u,⟨source_trans ⟨1,.single firstF,.refl _ _⟩ pathF⟩,
    ⟨(⟨1,.single firstV,.refl _ _⟩ : RootPath.Prefix (rootWrites a) _ _).trans pathV⟩,after,tailF,tailV⟩

#print axioms finish
#print axioms replay
end SInline.RootEofLoop
