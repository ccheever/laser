import Validator.Showcase.LexerLeaf.Scanners.Common
import Validator.Showcase.FragmentV1Rules.AllocLoops
import Validator.Showcase.FragmentV1Rules.LoopSteps
import Validator.Showcase.FragmentV1Rules.SafeLoops
import Validator.Showcase.FragmentV1Rules.ScopedControl

/-!
[inferred] The three numeric loops share checked header, continue and return composition.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — total numeric loops retain every annotation check.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

private theorem number_todo_eta {c : Config} {todo : List Task} (h : c.todo = todo) :
    {c with todo := todo} = c := by cases c; simp_all

/-- The invariant is independent of administrative continuation tasks. -/
theorem number_loop_rule {σ : Type} (a : EntryInput) (readonly : List Name)
    (prep : Stmt) (cond : Expr) (ann : LoopAnn) (body : Stmt)
    (Inv : Frame → State → List Caller → σ → Prop) (test : σ → Bool) (rank : σ → Nat)
    (Ret : List Value → Frame → State → List Caller → Prop)
    (checks : ∀ (c : Config) (x : σ), Inv c.frame c.state c.callers x →
      checkClauses c.frame c.state ann.invariants = .ok none ∧
      checkClauses c.frame c.state ann.rankChecks = .ok none ∧
      FragmentV1.eval c.frame c.state ann.rank = .ok (u64 (rank x)) ∧ rank x < 2^64)
    (extra : ann.extraRanks = []) (iteration : ann.iterationInvariants = [])
    (sign : ∀ f, rankSign f ann.rank = .ok .unsigned)
    (prepare : ∀ (c : Config) (x : σ), Inv c.frame c.state c.callers x →
      ∃ t, Checked lexerS3 a prep c .normal [] t ∧ t.frame = c.frame ∧
        AllocReadEffect readonly c.frame c.state t.state ∧ Inv t.frame t.state t.callers x ∧
        evalBool t.frame t.state cond = .ok (test x))
    (advance : ∀ (c : Config) (x : σ), Inv c.frame c.state c.callers x → test x = true →
      ∃ (flow : Flow) (t : Config), Checked lexerS3 a body c flow.exit flow.values t ∧ t.frame = c.frame ∧
        AllocReadEffect readonly c.frame c.state t.state ∧ ExitStack flow c t ∧
        ((∃ vs, flow = .returned vs ∧ Ret vs t.frame t.state t.callers) ∨
          ∃ y, (flow = .normal ∨ flow = .continueLoop) ∧
            Inv t.frame t.state t.callers y ∧ rank y < rank x))
    (c : Config) (x : σ) (initialInv : Inv c.frame c.state c.callers x) :
    ∃ (flow : Flow) (t : Config), Checked lexerS3 a (.while prep cond ann body) c flow.exit flow.values t ∧
      t.frame = c.frame ∧ AllocReadEffect readonly c.frame c.state t.state ∧
      ((flow = .normal ∧ ∃ y, Inv t.frame t.state t.callers y ∧ test y = false) ∨
        ∃ vs, flow = .returned vs ∧ Ret vs t.frame t.state t.callers) := by
  classical
  let Header : Config → Prop := fun d => ∃ y previous,
    Inv d.frame d.state d.callers y ∧
    d.todo = .loopHead prep cond ann body previous :: c.todo ∧
    (previous = none ∨ ∃ old, previous = some [old] ∧ rank y < old)
  let Done : Config → Prop := fun d =>
    (d.todo = c.todo ∧ ∃ y, Inv d.frame d.state d.callers y ∧ test y = false) ∨
    ∃ vs es rest, d.todo = .stmt (.ret es) :: rest ∧
      evalList d.frame d.state es = .ok vs ∧ Ret vs d.frame d.state d.callers
  -- A header's mathematical rank is recovered by choice from its invariant witness.
  let measure : Config → Nat := fun d => if h : Header d then rank h.choose else 0
  have progress : ∀ d, Header d →
      (∃ t, AllocReadPath lexerS3 a readonly d t ∧ Done t) ∨
      ∃ t, AllocReadPath lexerS3 a readonly d t ∧ Header t ∧ measure t < measure d := by
    intro d hd
    let y := hd.choose
    obtain ⟨previous,hinv,htodo,hprevious⟩ := hd.choose_spec
    have measureD : measure d = rank y := by simp only [measure,dif_pos hd]; rfl
    let prepBase := {d with todo := .loopTest prep cond ann body previous :: c.todo}
    have head := step_loopHead (prep := prep) (cond := cond) (body := body) (previous := previous)
      lexerS3 {d with todo := c.todo} (checks d y hinv).1
    change step lexerS3 {d with todo := .loopHead prep cond ann body previous :: c.todo} =
      .next {prepBase with todo := .stmt prep :: prepBase.todo} at head
    rw [number_todo_eta htodo] at head
    obtain ⟨middle,hprep,hframe,heffect,hmid,testMid⟩ := prepare prepBase y hinv
    have prefix_ := (AllocReadPath.todoStep lexerS3 a readonly d head).trans (hprep.allocReadPath hframe heffect)
    have todoMid : middle.todo = .loopTest prep cond ann body previous :: c.todo := by
      cases hprep.segment with | normal path rest scope => exact rest
    by_cases more : test y = true
    · let r := rank y
      let bodyBase := {middle with todo := .loopNext prep cond ann body [r] :: c.todo}
      have ck := checks middle y hmid
      have testStep := step_loopTest_true (prep := prep) (cond := cond) (ann := ann) (body := body)
        (previous := previous) lexerS3 {middle with todo := c.todo} r (by simpa only [more] using testMid)
        (by rw [iteration]; rfl) ck.2.1 extra (sign middle.frame) ck.2.2.1 ck.2.2.2 hprevious
      change step lexerS3 {middle with todo := .loopTest prep cond ann body previous :: c.todo} =
        .next {bodyBase with todo := .stmt body :: bodyBase.todo} at testStep
      rw [number_todo_eta todoMid] at testStep
      obtain ⟨flow,last,hbody,lastFrame,lastEffect,stack,post⟩ := advance bodyBase y hmid more
      have prefixBody := prefix_.trans ((AllocReadPath.todoStep lexerS3 a readonly middle testStep).trans
        (hbody.allocReadPath lastFrame lastEffect))
      rcases post with ⟨vs,rfl,hret⟩ | ⟨z,hflow,hnext,hless⟩
      · obtain ⟨es,rest,pending,values⟩ := hbody.pending_return
        exact Or.inl ⟨last,prefixBody,Or.inr ⟨vs,es,rest,pending,values,hret⟩⟩
      · let next := {last with todo := .loopHead prep cond ann body (some [r]) :: c.todo}
        have transfer : AllocReadPath lexerS3 a readonly last next := by
          rcases hflow with rfl | rfl
          · have pending : last.todo = .loopNext prep cond ann body [r] :: c.todo := by
              cases hbody.segment with | normal path rest scope => exact rest
            have hn := step_loopNext (prep := prep) (cond := cond) (ann := ann) (body := body) (rank := [r])
              lexerS3 {last with todo := c.todo}
            change step lexerS3 {last with todo := .loopNext prep cond ann body [r] :: c.todo} = .next next at hn
            rw [number_todo_eta pending] at hn
            exact AllocReadPath.todoStep lexerS3 a readonly last hn
          · obtain ⟨rest,pending⟩ : ∃ rest, last.todo = .stmt .continueLoop :: rest := by
              cases hbody.segment with | continueLoop path pending scope => exact ⟨_,pending⟩
            have exit_ : loopExit true rest = .ok (.loopHead prep cond ann body (some [r]) :: c.todo) := by
              simpa [bodyBase,pending,loopExit,Pure.pure,Except.pure] using stack true
            have hc := step_continueLoop lexerS3 last exit_
            rw [number_todo_eta pending] at hc
            exact AllocReadPath.todoStep lexerS3 a readonly last hc
        have hn : Header next := ⟨z,some [r],hnext,rfl,Or.inr ⟨r,rfl,hless⟩⟩
        -- Choice need not select z; recover its rank from the actual rank expression.
        have chosenRank : rank hn.choose = rank z := by
          have hchosen := (checks next hn.choose hn.choose_spec.choose_spec.1).2.2.1
          have hz := (checks next z hnext).2.2.1
          rw [hz] at hchosen
          have hnat : rank z % 2^64 = rank hn.choose % 2^64 := by
            have eqv := Except.ok.inj hchosen
            have hnats := congrArg (fun v : Value => match v with | .bits _ b => b.toNat | _ => 0) eqv
            exact hnats
          have hzBound := (checks next z hnext).2.2.2
          have hcBound := (checks next hn.choose hn.choose_spec.choose_spec.1).2.2.2
          simpa only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt hzBound,Nat.mod_eq_of_lt hcBound] using hnat.symm
        refine Or.inr ⟨next,prefixBody.trans transfer,hn,?_⟩
        rw [measureD]
        simpa only [measure,dif_pos hn,chosenRank] using hless
    · have stop : test y = false := by cases ht : test y <;> simp_all
      have hs := step_loopTest_false (prep := prep) (cond := cond) (ann := ann) (body := body)
        (previous := previous) lexerS3 {middle with todo := c.todo} (by simpa only [stop] using testMid)
      change step lexerS3 {middle with todo := .loopTest prep cond ann body previous :: c.todo} =
        .next {middle with todo := c.todo} at hs
      rw [number_todo_eta todoMid] at hs
      exact Or.inl ⟨{middle with todo := c.todo},prefix_.trans (AllocReadPath.todoStep lexerS3 a readonly middle hs),
        Or.inl ⟨rfl,y,hmid,stop⟩⟩
  let initial := {c with todo := .loopHead prep cond ann body none :: c.todo}
  obtain ⟨t,path,post⟩ := AllocReadPath.by_rank lexerS3 a readonly Header measure Done progress initial
    ⟨x,none,initialInv,rfl,Or.inl rfl⟩
  obtain ⟨n,hp,hs,hm,hf,hcall,he⟩ := path
  have pathWhile : Steps lexerS3 (n+1) {c with todo := .stmt (.while prep cond ann body) :: c.todo} t :=
    .cons (step_while lexerS3 c prep body cond ann) hp
  have safeWhile : AccessSafe lexerS3 a (n+1) {c with todo := .stmt (.while prep cond ann body) :: c.todo} := by
    rw [AccessSafe,step_while]; exact ⟨Or.inl rfl,hs⟩
  rcases post with ⟨rest,normal⟩ | ⟨vs,es,rest,pending,values,hret⟩
  · exact ⟨.normal,t,⟨n+1,.normal pathWhile rest hcall,safeWhile,hm⟩,hf,he,Or.inl ⟨rfl,normal⟩⟩
  · exact ⟨.returned vs,t,⟨n+1,.returned pathWhile pending hcall values,safeWhile,hm⟩,hf,he,
      Or.inr ⟨vs,rfl,hret⟩⟩

#print axioms number_loop_rule
end Validator.Showcase.FragmentV1.Lexer.Scanners
