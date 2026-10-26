import S4Shape.V2.Prep.RootChoiceCoverage

-- @ref LLP 0002.003#118-s4-the-route — cover the declaration depth reset and both actual newline implementations under S3's one-slot ledger.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootSplit RootSplit.Structural RootSplit.Snapshot
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 5000000
set_option maxRecDepth 32768
set_option linter.unusedSimpArgs false

theorem root_declaration_yes_covered (a : EntryInput) (helpers : HelperSummaries a)
    (c : Config) (s : LexState) (pre : RootPre a entry)
    (source : RootSourceAt entry {c with todo := .stmt declYes :: c.todo}) (count : Nat)
    (current : Current a c s count) (stack : IndentStack a c a.scratch count s.base)
    (ledger : Ledger a s count) (positive : 0 < s.depth) :
    ∃ t, Checked lexerS3 a declYes c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ Current a t (resetState s) count ∧
      IndentStack a t a.scratch count s.base ∧ Keeps postKeep c t ∧
      RootCoveredPath a entry {c with todo := .stmt declYes :: c.todo} t := by
  have pending : pendingNewline s = 1 := by simp [pendingNewline,show s.depth ≠ 0 by omega]
  have credit : Credit a s.ntok 1 := by
    have old := ledger.1.2.2.2
    rw [pending] at old
    exact ⟨by have := old.1; omega,old.2⟩
  let d1 := {c with todo := .stmt (.seq depthAssign newlineChoice) :: c.todo}
  obtain ⟨m1,h1,l1,e1,a1,k1,cov1⟩ := root_pure_covered (entry := entry) a depthSetup d1 keep (Split.live_todo current.2.1 _)
    keep_params (by intro nv hm; contradiction) depth_setup_exec
  have rhs := snapshot_inputs a1 (xs := [("$assignmentRhs124",u64 0)]) (by simp [Symbolic.read,Option.toExcept])
  have cm1 := current_after_scalar current e1 h1.immutable (Keeps.state k1)
  have sm1 := stack_after_pure e1 stack
  let d2 := {m1 with todo := .stmt newlineChoice :: c.todo}
  have first := source_seq_step (c := {c with todo := .stmt declYes :: c.todo})
    (show ( {c with todo := .stmt declYes :: c.todo} : Config).todo = .stmt (.seq depthSetup (.seq depthAssign newlineChoice)) :: c.todo from rfl)
  have prefix1 : RootCoveredPath a entry {c with todo := .stmt declYes :: c.todo} m1 :=
    (root_covered_todo_step (Split.live_todo current.2.1 _) first).trans cov1
  have second := source_seq_step (show m1.todo = .stmt (.seq depthAssign newlineChoice) :: c.todo from normal_todo h1)
  have secondCov := root_covered_todo_step (a := a) (entry := entry) l1 second
  obtain ⟨m2,h2,e2,⟨cm2,sm2,k2⟩,cov2⟩ := root_depth_assign_covered pre d2 s
    ((source.after prefix1).after secondCov) (current_todo cm1 _) sm1 rhs
  let d3 := {m2 with todo := c.todo}
  have prefix2 := prefix1.trans (secondCov.trans cov2)
  have choiceEq : {d3 with todo := .stmt newlineChoice :: d3.todo} = m2 := Split.restore_todo (normal_todo h2)
  have choiceSource : RootSourceAt entry {d3 with todo := .stmt newlineChoice :: d3.todo} := by
    rw [choiceEq]
    exact source.after prefix2
  obtain ⟨t,h3,e3,ct,st,k3,cov3⟩ := root_choice_covered a helpers d3 (zeroDepth s) pre choiceSource count s.base
    (current_todo cm2 _) sm2 credit
  refine ⟨t,?_,(e1.weaken (fun _ h => False.elim h)).trans
      ((e2.weaken (fun _ h => False.elim h)).trans e3),?_,st,?_,?_⟩
  · rw [declYes_shape]
    exact checked_seq h1 (checked_seq h2 h3)
  · simpa only [resetState,emitted,zeroDepth] using ct
  · intro name member
    have parts := List.mem_filter.mp member
    have ne := Bool.and_eq_true_iff.mp parts.2
    have in2 : name ∈ depthKeep := List.mem_filter.mpr ⟨parts.1,ne.2⟩
    have in3 : name ∈ manualKeep := List.mem_filter.mpr ⟨parts.1,ne.1⟩
    exact (k3 name in3).trans ((k2 name in2).trans (k1 name parts.1))

  · have cov3' : RootCoveredPath a entry m2 t := by rwa [choiceEq] at cov3
    exact prefix2.trans cov3'

#print axioms root_declaration_yes_covered
end S4Shape.Callee
