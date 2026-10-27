import S4Shape.V2.RootJoint.PhysicalCertificates

-- @ref LLP 0002.003#118-s4-the-route — make the existing cursor induction program-parametric while retaining the original joint invariant supplied by its caller.
namespace SInline.CursorLoop
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape.V2.RootJoint
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

structure ReadPaths (targetProgram : Program) (a : EntryInput) (c d t u : Config) : Prop where
  frozen : ReadPath lexerS3 a RootPhysical.keep c t
  variant : ReadPath targetProgram a RootPhysical.keep d u

theorem ReadPaths.trans (first : ReadPaths targetProgram a c d t u) (last : ReadPaths targetProgram a t u f v) : ReadPaths targetProgram a c d f v :=
  ⟨first.frozen.trans last.frozen,first.variant.trans last.variant⟩

theorem cursor_loop (targetProgram : Program) (a : EntryInput) (prepF prepV bodyF bodyV : Stmt) (condF condV : Expr)
    (annF annV : LoopAnn) (limit : Nat) (limitBound : limit < 2^64) (test : Nat → Bool)
    (inv : Config → Config → Nat → Prop)
    (stable : ∀ c d i tasksF tasksV, inv c d i → inv {c with todo := tasksF} {d with todo := tasksV} i)
    (header : ∀ c d i, inv c d i →
      checkClauses c.frame c.state annF.invariants = .ok none ∧
      checkClauses d.frame d.state annV.invariants = .ok none)
    (prepare : ∀ c d i, inv c d i → ∃ t u,
      Checked lexerS3 a prepF c .normal [] t ∧ Checked targetProgram a prepV d .normal [] u ∧
      t.frame = c.frame ∧ u.frame = d.frame ∧
      ReadEffect RootPhysical.keep c.frame c.state t.state ∧ ReadEffect RootPhysical.keep d.frame d.state u.state ∧
      inv t u i ∧ evalBool t.frame t.state condF = .ok (test i) ∧ evalBool u.frame u.state condV = .ok (test i))
    (ranks : ∀ c d i, inv c d i →
      (checkClauses c.frame c.state annF.iterationInvariants = .ok none ∧
       checkClauses c.frame c.state annF.rankChecks = .ok none ∧ annF.extraRanks = [] ∧
       rankSign c.frame annF.rank = .ok .unsigned ∧ eval c.frame c.state annF.rank = .ok (u64 (limit-i))) ∧
      (checkClauses d.frame d.state annV.iterationInvariants = .ok none ∧
       checkClauses d.frame d.state annV.rankChecks = .ok none ∧ annV.extraRanks = [] ∧
       rankSign d.frame annV.rank = .ok .unsigned ∧ eval d.frame d.state annV.rank = .ok (u64 (limit-i))))
    (advance : ∀ c d i, inv c d i → test i = true → i < limit ∧ ∃ t u,
      Checked lexerS3 a bodyF c .normal [] t ∧ Checked targetProgram a bodyV d .normal [] u ∧
      t.frame = c.frame ∧ u.frame = d.frame ∧
      ReadEffect RootPhysical.keep c.frame c.state t.state ∧ ReadEffect RootPhysical.keep d.frame d.state u.state ∧ inv t u (i+1))
    (c d : Config) (cursor : Nat) (previous : Option (List Nat)) (bound : cursor ≤ limit)
    (initial : inv c d cursor)
    (decrease : previous = none ∨ ∃ old, previous = some [old] ∧ limit-cursor < old) :
    ∃ t u finish,
      ReadPaths targetProgram a {c with todo := .loopHead prepF condF annF bodyF previous :: c.todo}
        {d with todo := .loopHead prepV condV annV bodyV previous :: d.todo} t u ∧
      inv t u finish ∧ test finish = false ∧ t.todo = c.todo ∧ u.todo = d.todo := by
  suffices ∀ rank c d cursor previous, limit-cursor = rank → cursor ≤ limit → inv c d cursor →
      (previous = none ∨ ∃ old, previous = some [old] ∧ limit-cursor < old) →
      ∃ t u finish, ReadPaths targetProgram a
        {c with todo := .loopHead prepF condF annF bodyF previous :: c.todo}
        {d with todo := .loopHead prepV condV annV bodyV previous :: d.todo} t u ∧
        inv t u finish ∧ test finish = false ∧ t.todo = c.todo ∧ u.todo = d.todo by
    exact this _ c d cursor previous rfl bound initial decrease
  intro rank
  induction rank using Nat.strongRecOn with
  | ind rank ih =>
    intro c d cursor previous rankEq bound initial decrease
    let f := {c with todo := .loopTest prepF condF annF bodyF previous :: c.todo}
    let v := {d with todo := .loopTest prepV condV annV bodyV previous :: d.todo}
    have checks := header c d cursor initial
    have firstF := ReadPath.todoStep lexerS3 a RootPhysical.keep
      {c with todo := .loopHead prepF condF annF bodyF previous :: c.todo}
      (step_loopHead lexerS3 c checks.1)
    have firstV := ReadPath.todoStep targetProgram a RootPhysical.keep
      {d with todo := .loopHead prepV condV annV bodyV previous :: d.todo}
      (step_loopHead targetProgram d checks.2)
    obtain ⟨p,q,prepF',prepV',frameF,frameV,readF,readV,mid,testF,testV⟩ :=
      prepare f v cursor (stable _ _ _ _ _ initial)
    have joined : ReadPaths targetProgram a _ _ p q :=
      ⟨firstF.trans (prepF'.readPath frameF readF),firstV.trans (prepV'.readPath frameV readV)⟩
    have pTodo : p.todo = .loopTest prepF condF annF bodyF previous :: c.todo := by cases prepF'.segment <;> assumption
    have qTodo : q.todo = .loopTest prepV condV annV bodyV previous :: d.todo := by cases prepV'.segment <;> assumption
    cases selected : test cursor with
    | false =>
      have nextF : step lexerS3 p = .next {p with todo := c.todo} := by
        have law := step_loopTest_false (prep := prepF) (body := bodyF) (ann := annF)
          (previous := previous) lexerS3 {p with todo := c.todo} (by simpa only [selected] using testF)
        simpa only [Split.restore_todo pTodo] using law
      have nextV : step targetProgram q = .next {q with todo := d.todo} := by
        have law := step_loopTest_false (prep := prepV) (body := bodyV) (ann := annV)
          (previous := previous) targetProgram {q with todo := d.todo} (by simpa only [selected] using testV)
        simpa only [Split.restore_todo qTodo] using law
      exact ⟨_,_,cursor,joined.trans ⟨ReadPath.todoStep _ _ _ _ nextF,ReadPath.todoStep _ _ _ _ nextV⟩,
        stable _ _ _ _ _ mid,selected,rfl,rfl⟩
    | true =>
      obtain ⟨⟨iterationF,checksF,extraF,signF,measureF⟩,⟨iterationV,checksV,extraV,signV,measureV⟩⟩ := ranks p q cursor mid
      have nextF : step lexerS3 p = .next {p with todo := .stmt bodyF :: .loopNext prepF condF annF bodyF [limit-cursor] :: c.todo} := by
        have law := step_loopTest_true (prep := prepF) (body := bodyF) (previous := previous)
          lexerS3 {p with todo := c.todo} (limit-cursor) (by simpa only [selected] using testF)
          iterationF checksF extraF signF measureF (by omega) decrease
        simpa only [Split.restore_todo pTodo] using law
      have nextV : step targetProgram q = .next {q with todo := .stmt bodyV :: .loopNext prepV condV annV bodyV [limit-cursor] :: d.todo} := by
        have law := step_loopTest_true (prep := prepV) (body := bodyV) (previous := previous)
          targetProgram {q with todo := d.todo} (limit-cursor) (by simpa only [selected] using testV)
          iterationV checksV extraV signV measureV (by omega) decrease
        simpa only [Split.restore_todo qTodo] using law
      let f' := {p with todo := .loopNext prepF condF annF bodyF [limit-cursor] :: c.todo}
      let v' := {q with todo := .loopNext prepV condV annV bodyV [limit-cursor] :: d.todo}
      obtain ⟨inside,t,u,bodyF',bodyV',frameF',frameV',readF',readV',after⟩ :=
        advance f' v' cursor (stable _ _ _ _ _ mid) selected
      have tTodo : t.todo = .loopNext prepF condF annF bodyF [limit-cursor] :: c.todo := by cases bodyF'.segment <;> assumption
      have uTodo : u.todo = .loopNext prepV condV annV bodyV [limit-cursor] :: d.todo := by cases bodyV'.segment <;> assumption
      have backF : step lexerS3 t = .next {t with todo := .loopHead prepF condF annF bodyF (some [limit-cursor]) :: c.todo} := by
        have law := step_loopNext (prep := prepF) (cond := condF) (ann := annF) (body := bodyF)
          (rank := [limit-cursor]) lexerS3 {t with todo := c.todo}
        simpa only [Split.restore_todo tTodo] using law
      have backV : step targetProgram u = .next {u with todo := .loopHead prepV condV annV bodyV (some [limit-cursor]) :: d.todo} := by
        have law := step_loopNext (prep := prepV) (cond := condV) (ann := annV) (body := bodyV)
          (rank := [limit-cursor]) targetProgram {u with todo := d.todo}
        simpa only [Split.restore_todo uTodo] using law
      have path : ReadPaths targetProgram a _ _ _ _ := (joined.trans
        ⟨ReadPath.todoStep _ _ _ _ nextF,ReadPath.todoStep _ _ _ _ nextV⟩).trans
        ⟨bodyF'.readPath frameF' readF',bodyV'.readPath frameV' readV'⟩
      have back := path.trans ⟨ReadPath.todoStep _ _ _ _ backF,ReadPath.todoStep _ _ _ _ backV⟩
      obtain ⟨finalF,finalV,finish,tail,final,stopped,lastF,lastV⟩ := ih (limit-(cursor+1)) (by omega)
        {t with todo := c.todo} {u with todo := d.todo} (cursor+1) (some [limit-cursor]) rfl (by omega)
        (stable _ _ _ _ _ after) (Or.inr ⟨limit-cursor,rfl,by omega⟩)
      exact ⟨finalF,finalV,finish,back.trans tail,final,stopped,lastF,lastV⟩

#print axioms cursor_loop
end SInline.CursorLoop
