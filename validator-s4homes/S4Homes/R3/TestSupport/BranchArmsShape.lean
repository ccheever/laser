import S4Homes.R3.TestSupport.BranchExpressionShape

import S4Homes.R3.Contracts

/-!
[observed] Transport of S3 `Simulation/Statements/BranchArmsShape.lean` to the
configured executable builder. Only the S4 syntax representation is changed.
-- @ref LLP 0002.003#118-s4-the-route — reuse the proved S3 control proof for configured recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.TestSupport
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Statements (bind_ok)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

def afterYes (ctx : Context) (path : List Nat) (exits : Exits) (continuation : ControlPoint)
    (no : Stmt) (noLabel joinLabel finish : Label) : Build Unit := do
  emit (.branch false joinLabel)
  mark noLabel
  statement ctx (path++[3]) exits continuation no
  mark joinLabel
  mark finish

theorem tail_afterYes (ctx : Context) (path : List Nat) (exits : Exits) (continuation : ControlPoint)
    (no : Stmt) (noLabel joinLabel finish : Label) :
    Tail (afterYes ctx path exits continuation no noLabel joinLabel finish) := by
  unfold afterYes
  repeat' (first
    | exact tail_emit _
    | exact tail_statement _ _ _ _ _
    | (refine tail_bind _ _ ?_ (fun value => ?_)))

theorem afterCondition_arms {ctx : Context} {path : List Nat} {exits : Exits} {continuation : ControlPoint}
    {yes no : Stmt} {noLabel joinLabel finish : Label} {input output : BuildState}
    (h : (afterCondition ctx path exits continuation yes no noLabel joinLabel finish).run input = .ok ((), output)) :
    ∃ yesFresh noFresh yesRest beforeNo noRest,
      rootSymbolic ctx (path++[2]) exits yes yesFresh ∈ output.nodes ∧
      rootSymbolic ctx (path++[3]) exits no noFresh ∈ output.nodes ∧
      output.items.reverse = input.items.reverse ++ .compareBranch .x64 false 0 noLabel ::
        .label (labelAt yesFresh) :: yesRest ∧
      output.items.reverse = beforeNo ++ .label noLabel :: .label (labelAt noFresh) :: noRest := by
  let tested : BuildState := {input with items := .compareBranch .x64 false 0 noLabel :: input.items}
  change (do statement ctx (path++[2]) exits continuation yes
             afterYes ctx path exits continuation no noLabel joinLabel finish).run tested = .ok ((), output) at h
  rw [StateT.run_bind] at h
  obtain ⟨pair, yesRun, suffixRun⟩ := (bind_ok _ _ _).mp h
  rcases pair with ⟨value, yesEnd⟩
  cases value
  obtain ⟨yesMember, yesTail, yesItems⟩ := statement_root yesRun
  obtain ⟨suffix, _, suffixEq⟩ := isolate (tail_afterYes ctx path exits continuation no noLabel joinLabel finish) suffixRun
  let headed : BuildState := {yesEnd with items := .label noLabel :: .branch false joinLabel :: yesEnd.items}
  change (do statement ctx (path++[3]) exits continuation no; mark joinLabel; mark finish).run headed = .ok ((), output) at suffixRun
  rw [StateT.run_bind] at suffixRun
  obtain ⟨pair, noRun, finalRun⟩ := (bind_ok _ _ _).mp suffixRun
  rcases pair with ⟨value, noEnd⟩
  cases value
  obtain ⟨noMember, noTail, noItems⟩ := statement_root noRun
  have outputEq : output = {noEnd with items := .label finish :: .label joinLabel :: noEnd.items} :=
    (congrArg Prod.snd (Except.ok.inj finalRun)).symm
  refine ⟨input.fresh, yesEnd.fresh, yesTail++suffix.items.reverse,
    yesEnd.items.reverse++[.branch false joinLabel], noTail++[.label joinLabel, .label finish], ?_, ?_, ?_, ?_⟩
  · simp only [tested] at yesMember
    simp [suffixEq, appendTail, yesMember]
  · simp [outputEq, noMember, headed]
  · simp [suffixEq, appendTail, yesItems, tested, List.reverse_append, List.append_assoc]
  · simp [outputEq, noItems, headed, List.append_assoc]

#print axioms afterCondition_arms
end Validator.Lower.FragmentV1.S4Homes.R3.TestSupport
