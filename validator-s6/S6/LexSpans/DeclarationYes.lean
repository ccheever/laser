import S6.LexSpans.ChoiceJoint
import Validator.Showcase.LexerCore.RootSnapshot.DeclarationYes

/-!
[inferred] The selected declaration arm resets depth by a real field write,
then composes the checked manual/fallback newline at the resulting Scope.
-- @ref LLP 0002.003.001#8-the-s6-pilot — declaration reset and newline.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic S6.Surface S6.Pilot S6.ScanLine
open RootSplit RootSplit.Snapshot RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 14000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def declarationYesSource : List Surface.Stmt :=
  [.set (.field "s" "depth") (.num .size 0),.branch choiceCondition manualSource fallbackSource]

theorem declaration_yes_joint (a : EntryInput) (helpers : Joint.HelpersReady)
    (c : Config) (s : LexState) (count : Nat)
    (view : RootView a c source s count) (stack : IndentStack a c a.scratch count s.base)
    (ledger : Ledger a s count) (positive : 0 < s.depth) :
    ∃ t final, Checked lexerS3 a declYes c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ RootView a t final (resetState s) count ∧
      IndentStack a t a.scratch count s.base ∧ Keeps postKeep c t ∧
      ScanLine.Prefix fullLayouts fullProgram declarationYesSource source .normal final ∧ RootRest source final := by
  have current := view.ir
  have pending : pendingNewline s = 1 := by simp [pendingNewline,show s.depth ≠ 0 by omega]
  have credit : Credit a s.ntok 1 := by
    have old := ledger.1.2.2.2
    rw [pending] at old
    exact ⟨by have := old.1; omega,old.2⟩
  let d1 := {c with todo := .stmt (.seq depthAssign newlineChoice) :: c.todo}
  obtain ⟨m1,h1,l1,e1,a1,k1⟩ := pure_checked a depthSetup d1 keep (Split.live_todo current.2.1 _)
    keep_params (by intro nv hm; contradiction) depth_setup_exec
  have rhs := snapshot_inputs a1 (xs := [("$assignmentRhs124",u64 0)]) (by simp [Symbolic.read,Option.toExcept])
  have cm1 := current_after_scalar current e1 h1.immutable (Keeps.state k1)
  have sm1 := stack_after_pure e1 stack
  have view1 := (view.with_todo (todo := d1.todo)).scalar_ir h1 e1 k1
  let d2 := {m1 with todo := .stmt newlineChoice :: c.todo}
  obtain ⟨m2,h2,e2,cm2,sm2,k2⟩ := depth_assign_checked a d2 s count s.base (current_todo cm1 _) sm1 rhs
  let d3 := {m2 with todo := c.todo}
  have consumed2 : Inputs m2 [("consumed@5293",u64 a.n)] := by
    intro pair member
    cases List.mem_singleton.mp member
    rw [k2 "consumed@5293" (by simp [RootSplit.Snapshot.depthKeep,keep])]
    exact view1.irConsumed ("consumed@5293",u64 a.n) (by simp)
  have heap2 : Joint.Entry.heap m2 source :=
    ⟨(funext fun addr => (e2.2.2.2.2.1 addr (by simp)).1).trans view1.heap.1,
      (funext fun addr => (e2.2.2.2.2.1 addr (by simp)).2).trans view1.heap.2⟩
  have view2 := view1.write_state (field := "depth") (n := 0) (by decide) cm2 consumed2 heap2
  obtain ⟨t,final,h3,e3,ct,st,k3,choiceSource,choiceRoots⟩ := choice_joint a helpers d3 (zeroDepth s) count s.base
    (view2.with_todo (todo := d3.todo)) sm2 credit
  have resetSource := state_set_path view.fields (field := "depth") (n := 0) (by decide) view.writableState
    (ExprPath.num (k := .size) (n := 0) (by decide))
  have sourcePath : ScanLine.Prefix fullLayouts fullProgram declarationYesSource source .normal final :=
    resetSource.append choiceSource
  have resetRoots : RootRest source (putField source "s" "depth" (Val.nat .size 0)) :=
    RootRest.local (field_effect ((state_fields view.fields) "depth" (Val.nat .size s.depth) (by simp [stateFields]))) (by simp [rootWorkingNames])
  refine ⟨t,final,?_,(e1.weaken (fun _ h => False.elim h)).trans
      ((e2.weaken (fun _ h => False.elim h)).trans e3),?_,st,?_,sourcePath,resetRoots.trans choiceRoots⟩
  · rw [declYes_shape]
    exact checked_seq h1 (checked_seq h2 h3)
  · simpa only [resetState,emitted,zeroDepth] using ct
  · intro name member
    have parts := List.mem_filter.mp member
    have ne := Bool.and_eq_true_iff.mp parts.2
    have in2 : name ∈ RootSplit.Snapshot.depthKeep := List.mem_filter.mpr ⟨parts.1,ne.2⟩
    have in3 : name ∈ manualKeep := List.mem_filter.mpr ⟨parts.1,ne.1⟩
    exact (k3 name in3).trans ((k2 name in2).trans (k1 name parts.1))


#print axioms declaration_yes_joint
end S6.LexSpans
