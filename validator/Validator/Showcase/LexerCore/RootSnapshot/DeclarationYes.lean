import Validator.Showcase.LexerCore.RootSnapshot.DepthReset
import Validator.Showcase.LexerCore.RootSnapshot.Choice
import Validator.Showcase.LexerCore.RootSnapshot.Accounting

/-! [inferred] A declaration pays the deferred newline and resets depth.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — checked execution implements both ledger transfers.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
open Hoare Hoare.Symbolic Structural
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def postKeep : List Name := keep.filter (fun name => name != "s@5117.ntok" && name != "s@5117.depth")

theorem declaration_yes_checked (a : EntryInput) (helpers : HelperSummaries a)
    (c : Config) (s : LexState) (count : Nat)
    (current : Current a c s count) (stack : IndentStack a c a.scratch count s.base)
    (ledger : Ledger a s count) (positive : 0 < s.depth) :
    ∃ t, Checked lexerS3 a declYes c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ Current a t (resetState s) count ∧
      IndentStack a t a.scratch count s.base ∧ Keeps postKeep c t := by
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
  let d2 := {m1 with todo := .stmt newlineChoice :: c.todo}
  obtain ⟨m2,h2,e2,cm2,sm2,k2⟩ := depth_assign_checked a d2 s count s.base (current_todo cm1 _) sm1 rhs
  let d3 := {m2 with todo := c.todo}
  obtain ⟨t,h3,e3,ct,st,k3⟩ := choice_checked a helpers d3 (zeroDepth s) count s.base
    (current_todo cm2 _) sm2 credit
  refine ⟨t,?_,(e1.weaken (fun _ h => False.elim h)).trans
      ((e2.weaken (fun _ h => False.elim h)).trans e3),?_,st,?_⟩
  · rw [declYes_shape]
    exact checked_seq h1 (checked_seq h2 h3)
  · simpa only [resetState,emitted,zeroDepth] using ct
  · intro name member
    have parts := List.mem_filter.mp member
    have ne := Bool.and_eq_true_iff.mp parts.2
    have in2 : name ∈ depthKeep := List.mem_filter.mpr ⟨parts.1,ne.2⟩
    have in3 : name ∈ manualKeep := List.mem_filter.mpr ⟨parts.1,ne.1⟩
    exact (k3 name in3).trans ((k2 name in2).trans (k1 name parts.1))

#print axioms declaration_yes_checked
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
