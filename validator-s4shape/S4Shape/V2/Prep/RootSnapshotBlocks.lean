import S4Shape.V2.Prep.RootDeclarationCallCoverage

-- @ref LLP 0002.003#118-s4-the-route — reuse S3's call-free manual newline, depth reset and snapshot copy blocks under their actual continuation.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootSplit RootSplit.Structural RootSplit.Snapshot
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 5000000
set_option maxRecDepth 32768
set_option linter.unusedSimpArgs false

theorem root_manual_covered (pre : RootPre a entry) (c : Config) (s : LexState)
    (source : RootSourceAt entry {c with todo := .stmt manualNewline :: c.todo})
    (current : Current a c s count) (stack : IndentStack a c a.scratch count paid)
    (positive : 0 < s.ntok) (credit : Credit a s.ntok 1) :
    ∃ t, Hoare.Checked lexerS3 a manualNewline c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (TokenRange a s.ntok 1) ∧
      (Current a t {s with ntok := s.ntok+1} count ∧ IndentStack a t a.scratch count paid ∧ Keeps manualKeep c t) ∧
      RootCoveredPath a entry {c with todo := .stmt manualNewline :: c.todo} t := by
  apply root_callfree_lift pre source current.2.2.1 ?_ (fun _ h => token_writes_root credit.1 h) ?_
    (manual_checked a {c with todo := []} s count paid (current_todo current _) stack positive credit)
  · unfold FlowTasks
    repeat' constructor
    all_goals decide +kernel
  · intro t todo post
    exact ⟨current_todo post.1 _,post.2⟩

theorem root_depth_assign_covered (pre : RootPre a entry) (c : Config) (s : LexState)
    (source : RootSourceAt entry {c with todo := .stmt depthAssign :: c.todo})
    (current : Current a c s count) (stack : IndentStack a c a.scratch count paid)
    (rhs : Inputs c [("$assignmentRhs124",u64 0)]) :
    ∃ t, Hoare.Checked lexerS3 a depthAssign c .normal [] t ∧ Effect LaserFragment.fn_935 c t (fun _ => False) ∧
      (Current a t (zeroDepth s) count ∧ IndentStack a t a.scratch count paid ∧ Keeps depthKeep c t) ∧
      RootCoveredPath a entry {c with todo := .stmt depthAssign :: c.todo} t := by
  apply root_callfree_lift pre source current.2.2.1 ?_ (fun _ h => False.elim h) ?_
    (depth_assign_checked a {c with todo := []} s count paid (current_todo current _) stack rhs)
  · unfold FlowTasks
    repeat' constructor
    all_goals decide +kernel
  · intro t todo post
    exact ⟨current_todo post.1 _,post.2⟩

theorem root_copy_tail_covered (pre : RootPre a entry) (c : Config) (s : LexState)
    (source : RootSourceAt entry {c with todo := .stmt (right snapshot) :: c.todo})
    (current : Current a c s count) (stack : IndentStack a c a.scratch count s.base)
    (depthBound : depth ≤ s.base)
    (savedReads : Inputs c [("saved_count@6571",u64 count),("saved_depth@6599",u64 depth)]) :
    ∃ t, Hoare.Checked lexerS3 a (right snapshot) c .normal [] t ∧ Effect LaserFragment.fn_935 c t (rootWrites a) ∧
      (Current a t s count ∧ IndentStack a t a.scratch count s.base ∧ SavedSnapshot a t count depth s.base ∧
        Keeps refusalKeep c t ∧ Inputs t [("refusal@6753",u32 0)]) ∧
      RootCoveredPath a entry {c with todo := .stmt (right snapshot) :: c.todo} t := by
  apply root_callfree_lift pre source current.2.2.1 ?_ (fun _ h => h) ?_
    (copy_tail_checked a {c with todo := []} s count depth (current_todo current _) stack depthBound savedReads)
  · unfold FlowTasks
    repeat' constructor
    all_goals decide +kernel
  · intro t todo post
    exact ⟨current_todo post.1 _,post.2⟩

#print axioms root_manual_covered
#print axioms root_copy_tail_covered
end S4Shape.Callee
