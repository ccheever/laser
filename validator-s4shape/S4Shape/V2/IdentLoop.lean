import S4Shape.V2.IdentFrame
import S4Shape.IdentFirstStop
import Validator.Showcase.FragmentV1Rules.AllocLoops

-- @ref LLP 0002.003#118-s4-the-route — actual V loop progress, nearest break, annotation checks and exact accepted prefix.
namespace S4Shape.V2.IdentProof
open S4Shape.IdentProof
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {c : Config} {start limit : Nat}

def rangeCond : Expr := Rewrite.bin .lt (.local "i@857") (.local "limit@824")
def rangeLoop : Stmt := .while .skip rangeCond identAnn identBody

private theorem todo_eta {c : Config} {todo : List Task} (h : c.todo = todo) :
    {c with todo := todo} = c := by cases c; simp_all

def RangeHeader (a : EntryInput) (start limit : Nat) (tail : List Task) (c : Config) : Prop :=
  ∃ cursor previous, RangeFrame a start limit c cursor ∧ start ≤ cursor ∧ cursor ≤ limit ∧
    c.todo = .loopHead .skip rangeCond identAnn identBody previous :: tail ∧
    (previous = none ∨ ∃ old, previous = some [old] ∧ limit-cursor < old) ∧
    ∀ i, start ≤ i → i < cursor → identAdmit a c.state.mem i limit = true

def RangeDone (a : EntryInput) (start limit : Nat) (tail : List Task) (c : Config) : Prop :=
  ∃ cursor, c.todo = tail ∧ RangeFrame a start limit c cursor ∧
    FirstStop (fun i => identAdmit a c.state.mem i limit) start limit cursor

theorem range_header_progress (a : EntryInput) (start limit : Nat) (tail : List Task)
    (hl : limit ≤ a.n) (c : Config) (header : RangeHeader a start limit tail c) :
    (∃ t, AllocReadPath shapeProgram a rangeProtected c t ∧ RangeDone a start limit tail t) ∨
    ∃ t, AllocReadPath shapeProgram a rangeProtected c t ∧ RangeHeader a start limit tail t ∧
      limit-rangeCurrent t < limit-rangeCurrent c := by
  obtain ⟨cursor,previous,facts,lower,upper,todo,decrease,accepted⟩ := header
  have hn := range_n_bound facts.toRangeContext
  let testBase := {c with todo := .loopTest .skip rangeCond identAnn identBody previous :: tail}
  let headEnd := {testBase with todo := .stmt .skip :: testBase.todo}
  have head := step_loopHead (prep := Stmt.skip) (cond := rangeCond) (body := identBody)
    (previous := previous) shapeProgram {c with todo := tail} (range_invariants (c := c) facts upper hl)
  change step shapeProgram {c with todo := .loopHead .skip rangeCond identAnn identBody previous :: tail} = .next headEnd at head
  rw [todo_eta todo] at head
  have headPath := AllocReadPath.todoStep shapeProgram a rangeProtected c head
  have skip : step shapeProgram headEnd = .next testBase := step_skip shapeProgram testBase
  have skipPath := AllocReadPath.todoStep shapeProgram a rangeProtected headEnd skip
  have prefix_ := headPath.trans skipPath
  by_cases gap : cursor < limit
  · have test : evalBool c.frame c.state rangeCond = .ok true := by
      simpa only [rangeCond,gap,decide_true] using range_condition (c := c) facts upper hl
    let measure := limit-cursor
    let bodyBase := {c with todo := .loopNext .skip rangeCond identAnn identBody [measure] :: tail}
    have htest := step_loopTest_true (prep := Stmt.skip) (cond := rangeCond) (body := identBody)
      (previous := previous) shapeProgram {c with todo := tail} measure test (by rfl) (by rfl)
      (by rfl) (by rfl) (range_rank (c := c) facts upper hl) (by dsimp [measure]; omega) decrease
    change step shapeProgram testBase = .next {bodyBase with todo := .stmt identBody :: bodyBase.todo} at htest
    have testPath := AllocReadPath.todoStep shapeProgram a rangeProtected testBase htest
    obtain ⟨env,executed,readCursor⟩ := range_body_exec a c.state.mem start limit cursor hn gap hl
    unfold rangeExec at executed
    obtain ⟨last,body,frame,effect,agree,stack⟩ := range_read_exec_sound bodyBase
      facts.shape facts.distinct facts.source facts.names (shapeFetch a c.state.mem)
      (shape_fetch_sound a bodyBase facts.source facts.pools) (Simple.agrees_of_inputs facts.inputs)
      facts.live.bounds facts.live.fresh facts.live.rank facts.live.ranks executed
    have bodyPath := body.allocReadPath frame effect
    have front := prefix_.trans (testPath.trans bodyPath)
    by_cases accepts : identAdmit a c.state.mem cursor limit = true
    · simp only [accepts,ite_true,Flow.exit,Flow.values] at body stack readCursor
      have lastFacts := range_frame_of_alloc (c := c) facts frame (checked_callers (c := bodyBase) body) effect (agree _ _ readCursor)
      have rest : last.todo = .loopNext .skip rangeCond identAnn identBody [measure] :: tail := by
        cases body.segment with | normal path rest scope => exact rest
      have next := step_loopNext (prep := Stmt.skip) (cond := rangeCond) (ann := identAnn)
        (body := identBody) (rank := [measure]) shapeProgram {last with todo := tail}
      change step shapeProgram {last with todo := .loopNext .skip rangeCond identAnn identBody [measure] :: tail} =
        .next {last with todo := .loopHead .skip rangeCond identAnn identBody (some [measure]) :: tail} at next
      rw [todo_eta rest] at next
      have nextPath := AllocReadPath.todoStep shapeProgram a rangeProtected last next
      let target := {last with todo := .loopHead .skip rangeCond identAnn identBody (some [measure]) :: tail}
      refine Or.inr ⟨target,front.trans nextPath,?_,?_⟩
      · refine ⟨cursor+1,some [measure],lastFacts.with_todo target.todo,by omega,by omega,rfl,
          Or.inr ⟨measure,rfl,by dsimp [measure]; omega⟩,?_⟩
        intro i lo hi
        change identAdmit a last.state.mem i limit = true
        rw [effect.memory]
        by_cases earlier : i < cursor
        · exact accepted i lo earlier
        · have same : i = cursor := by omega
          subst i
          exact accepts
      · change limit-rangeCurrent last < limit-rangeCurrent c
        rw [range_current lastFacts (by omega) hl,range_current facts upper hl]
        omega
    · have rejects : identAdmit a c.state.mem cursor limit = false := by
        cases test : identAdmit a c.state.mem cursor limit <;> simp_all
      simp only [rejects,Bool.false_eq_true,ite_false,Flow.exit,Flow.values,ExitStack] at body stack readCursor
      have lastFacts := range_frame_of_alloc (c := c) facts frame (checked_callers (c := bodyBase) body) effect (agree _ _ readCursor)
      obtain ⟨rest,pending⟩ : ∃ rest, last.todo = .stmt .breakLoop :: rest := by
        cases body.segment with | breakLoop path pending scope => exact ⟨_,pending⟩
      have exit : loopExit false rest = .ok (.loopBreak identAnn :: tail) := by
        have scope := stack false
        simpa only [pending,bodyBase,loopExit,Bool.false_eq_true,ite_false,Pure.pure,Except.pure] using scope
      have broken := step_breakLoop shapeProgram last exit
      rw [todo_eta pending] at broken
      have breakPath := AllocReadPath.todoStep shapeProgram a rangeProtected last broken
      have checked := step_loopBreak shapeProgram {last with todo := tail} (range_invariants (c := last) lastFacts upper hl)
      have checkPath := AllocReadPath.todoStep shapeProgram a rangeProtected
        {last with todo := .loopBreak identAnn :: tail} checked
      refine Or.inl ⟨{last with todo := tail},front.trans (breakPath.trans checkPath),cursor,rfl,lastFacts.with_todo tail,lower,upper,?_,?_⟩
      · simpa only [effect.memory] using rejects
      · intro i lo hi
        simpa only [effect.memory] using accepted i lo hi
  · have test : evalBool c.frame c.state rangeCond = .ok false := by
      simpa only [rangeCond,gap,decide_false] using range_condition (c := c) facts upper hl
    have done_ := step_loopTest_false (prep := Stmt.skip) (ann := identAnn) (body := identBody)
      (previous := previous) shapeProgram {c with todo := tail} test
    have path := AllocReadPath.todoStep shapeProgram a rangeProtected testBase done_
    refine Or.inl ⟨{c with todo := tail},prefix_.trans path,cursor,rfl,facts.with_todo tail,lower,upper,?_,accepted⟩
    simp [identAdmit,gap]

theorem range_loop_exact (c : Config) (facts : RangeFrame a start limit c start)
    (bound : start ≤ limit) (hl : limit ≤ a.n) :
    ∃ t result, Checked shapeProgram a rangeLoop c .normal [] t ∧ t.frame = c.frame ∧
      AllocReadEffect rangeProtected c.frame c.state t.state ∧ RangeFrame a start limit t result ∧
      FirstStop (fun i => identAdmit a c.state.mem i limit) start limit result := by
  let initial := {c with todo := .loopHead .skip rangeCond identAnn identBody none :: c.todo}
  have header : RangeHeader a start limit c.todo initial :=
    ⟨start,none,facts.with_todo initial.todo,Nat.le_refl _,bound,rfl,Or.inl rfl,by intros; omega⟩
  obtain ⟨t,path,result,rest,facts',stop⟩ := AllocReadPath.by_rank shapeProgram a rangeProtected
    (RangeHeader a start limit c.todo) (fun t => limit-rangeCurrent t)
    (RangeDone a start limit c.todo) (range_header_progress a start limit c.todo hl) initial header
  obtain ⟨n,hp,hs,hm,hf,hc,he⟩ := path
  exact ⟨t,result,checked_while_from_alloc_path shapeProgram a c rangeCond
    ⟨n,hp,hs,hm,hf,hc,he⟩ rest,hf,he,facts',by simpa only [he.memory] using stop⟩

#print axioms range_header_progress
#print axioms range_loop_exact
end S4Shape.V2.IdentProof
