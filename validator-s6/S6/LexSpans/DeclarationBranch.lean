import S6.LexSpans.DeclarationCall
import S6.LexSpans.ReadEffects

/-!+[inferred] The selected declaration call arm evaluates the real source
arguments, calls the joint, and copies its Boolean into the IR routing local.
-- @ref LLP 0002.003.001#8-the-s6-pilot — paired declaration short-circuit arm.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
open RootSplit.Snapshot RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 12000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem declaration_branch_joint (helpers : Joint.HelpersReady) (view : RootView a c source state count)
    (ordered : pos ≤ finish) (bound : finish ≤ a.n)
    (coords : Inputs c (declArgsEnv pos finish))
    (posRead : machineRead source.context source.loans "pos" = .ok (Val.nat .size pos))
    (endRead : machineRead source.context source.loans "end" = .ok (Val.nat .size finish)) :
    ∃ t b, Checked lexerS3 a declarationCallBranch c .normal [] t ∧
      Effect lexSpansFn c t (fun _ => False) ∧ Keeps keep c t ∧
      Inputs t [("$shortCircuitResult120",.bool b)] ∧
      ExprPath fullLayouts fullProgram (.call "declaration" [.var "b",.var "pos",.var "end"])
        source (.bool b) source := by
  let d1 := {c with todo := .stmt (.seq declarationCall declResult)::c.todo}
  obtain ⟨m1,h1,l1,e1,a1,k1⟩ := pure_checked a declArgs d1 keep (Split.live_todo view.ir.2.1 _)
    keep_params coords (decl_args_exec pos finish)
  have args : Inputs m1 [("$callArgument121",u64 pos),("$callArgument122",u64 finish)] := by
    apply snapshot_inputs a1
    simp [declArgsAfter,declArgsEnv,Hoare.Symbolic.read,Option.toExcept]
  have view1 := (view.with_todo (todo := d1.todo)).scalar_ir h1 e1 k1
  let d2 := {m1 with todo := .stmt declResult::c.todo}
  have src := RootPhysical.root_source view1.ir.1
  have sourceView := SourceView.of_shared src view1.params.source view1.heap.2
  obtain ⟨b,m2,h2,f2,c2,rEffect,result,sourceCall,heap,live,src2,guarantee,other⟩ :=
    declaration_call_joint helpers a d2 source pos finish src (Split.live_todo l1 _) ordered bound args sourceView
      (ExprPath.var (read_borrow_scalar posRead)) (ExprPath.var (read_borrow_scalar endRead)) view1.heap
  have e2 := root_alloc_effect (Split.live_todo l1 d2.todo) f2 c2 rEffect
  have k2 : Keeps keep d2 m2 := by
    intro name member
    rw [f2]
    exact rEffect.params name member
  let d3 := {m2 with todo := c.todo}
  have resultInputs : Inputs d3 [("$callResult123",.bool b)] := by
    intro pair member
    cases List.mem_singleton.mp member
    exact result
  obtain ⟨t,h3,l3,e3,a3,k3⟩ := pure_checked a declResult d3 keep (Split.live_todo live _)
    keep_params resultInputs (decl_result_exec b)
  have finalInput : Inputs t [("$shortCircuitResult120",.bool b)] := by
    apply snapshot_inputs a3
    simp [Hoare.Symbolic.read,Option.toExcept]
  exact ⟨t,b,checked_seq h1 (checked_seq h2 h3),e1.trans (e2.trans e3),
    k1.trans (k2.trans k3),finalInput,sourceCall⟩

#print axioms declaration_branch_joint
end S6.LexSpans
