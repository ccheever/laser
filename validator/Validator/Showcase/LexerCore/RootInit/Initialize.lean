import Validator.Showcase.LexerCore.RootInit.Paths

/-!
[inferred] Compose the frozen initialization, including the administrative sequence and loop steps.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — actual first root header.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Init
open Hoare.CoreRules
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem scalar_parts (hn : a.n ≤ 16777214) (hc : 2*a.n+1 ≤ a.tokenCapacity)
    (hcap : a.tokenCapacity < 2^53) : ∃ mid,
    Symbolic.exec fn.locals (fn.params.flatMap paramNames) (lengths a) (env a) first = .ok (mid,none) ∧
    Symbolic.exec fn.locals (fn.params.flatMap paramNames) (lengths a) mid second = .ok (resultEnv a,none) := by
  have run := scalar_run hn hc hcap
  change (do
    let (e,out) ← Symbolic.exec fn.locals (fn.params.flatMap paramNames) (lengths a) (env a) first
    match out with
    | some vs => pure (e,some vs)
    | none => Symbolic.exec fn.locals (fn.params.flatMap paramNames) (lengths a) e second) =
      .ok (resultEnv a,none) at run
  obtain ⟨⟨mid,out⟩,hfirst,hsecond⟩ := Symbolic.bind_ok.mp run
  cases out with
  | none => exact ⟨mid,hfirst,hsecond⟩
  | some vs => simp [Bind.bind,Except.bind,Pure.pure,Except.pure] at hsecond

theorem initialized (a : EntryInput) (m : Mem) (input : InputContract lexerS3 a m) :
    ∃ t, Path a (config a m) t ∧ LiveFrame fn t ∧ RootBuffers a t ∧ t.callers = [] ∧
      Inputs t (zero.values "s@5117" ++ [("count@5214",u64 1)]) ∧
      Inputs t [("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity),("consumed@5293",u64 a.n)] ∧
      LevelPrefix t a.scratch 1 ∧ levelIndent t a.scratch 0 = 0 ∧ t.todo = headTasks none := by
  let c := config a m
  have live0 : LiveFrame fn c := live a m
  have buf0 : RootBuffers a c := buffers input
  have agree0 : Symbolic.Agrees c.frame c.state (env a) := agrees_of_inputs (inputs a m)
  obtain ⟨mid,run1,run2⟩ := scalar_parts input.1 input.2.1 input.2.2.1
  let r1 : Stmt := .seq second (.seq stores afterStores)
  let d0 := {c with todo := [.stmt first,.stmt r1]}
  have p0 : Path a c d0 := unfold_seq live0 (by rfl)
  have l0 := Split.live_after live0 p0.effect
  have b0 : RootBuffers a d0 := buf0
  obtain ⟨c1,p1,l1,b1,e1,t1,_,_⟩ := scalar_path l0 b0 agree0 run1 (c := d0) rfl
  let r2 : Stmt := .seq stores afterStores
  let d1 := {c1 with todo := [.stmt second,.stmt r2]}
  have q1 : Path a c1 d1 := unfold_seq l1 t1
  have ld1 := Split.live_after l1 q1.effect
  have bd1 : RootBuffers a d1 := b1
  obtain ⟨c2,p2,l2,b2,e2,t2,_,_⟩ := scalar_path ld1 bd1 e1 run2 (c := d1) rfl
  let d2 := {c2 with todo := [.stmt stores,.stmt afterStores]}
  have q2 : Path a c2 d2 := unfold_seq l2 t2
  have ld2 := Split.live_after l2 q2.effect
  have bd2 : RootBuffers a d2 := b2
  obtain ⟨c3,p3,l3,b3,e3,t3,level,indent⟩ := stores_path ld2 bd2 e2 (c := d2) rfl
  let r3 : Stmt := .seq outer eof
  let d3 := {c3 with todo := [.stmt (.seq consumed r3),.stmt returnSetup]}
  have q3 : Path a c3 d3 := unfold_seq l3 t3
  have ld3 := Split.live_after l3 q3.effect
  let d4 := {c3 with todo := [.stmt consumed,.stmt r3,.stmt returnSetup]}
  have q4 : Path a d3 d4 := unfold_seq ld3 rfl
  have ld4 := Split.live_after ld3 q4.effect
  have bd4 : RootBuffers a d4 := b3
  obtain ⟨c4,p4,l4,b4,e4,t4,mem4,init4⟩ :=
    scalar_path ld4 bd4 e3 (consumed_run a) (c := d4) rfl
  let d5 := {c4 with todo := [.stmt outer,.stmt eof,.stmt returnSetup]}
  have q5 : Path a c4 d5 := unfold_seq l4 t4
  have ld5 := Split.live_after l4 q5.effect
  let t := {c4 with todo := headTasks none}
  have q6 : Path a d5 t := Split.Path.todoStep a ld5 (by rfl)
  have path := p0.trans (p1.trans (q1.trans (p2.trans (q2.trans
    (p3.trans (q3.trans (q4.trans (p4.trans (q5.trans q6)))))))))
  have finalReads : Inputs t (zero.values "s@5117" ++ [("count@5214",u64 1)]) ∧
      Inputs t [("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity),("consumed@5293",u64 a.n)] :=
    header_reads e4
  refine ⟨t,path,Split.live_after live0 path.effect,b4,?_,finalReads.1,finalReads.2,?_,?_,rfl⟩
  · exact path.effect.2.1
  · change LevelPrefix c4 a.scratch 1
    simpa only [LevelPrefix,Initialized,init4] using level
  · change levelIndent c4 a.scratch 0 = 0
    simpa only [levelIndent,mem4] using indent

#print axioms initialized
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Init
