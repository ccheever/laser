import Validator.Showcase.LexerCore.RootSnapshot.SetupCode
import Validator.Showcase.LexerCore.RootSnapshot.CopyLoop

/-! [inferred] The complete copy tail establishes the saved snapshot resource.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — checked snapshot copying and refusal initialization.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
open Hoare Hoare.Symbolic Structural
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem stack_after_pure (effect : Effect LaserFragment.fn_935 c t (fun _ => False))
    (stack : IndentStack a c base count paid) : IndentStack a t base count paid := by
  have mem : t.state.mem = c.state.mem := funext fun x => (effect.2.2.2.2.1 x (by simp)).1
  have init : t.state.initialized = c.state.initialized := funext fun x => (effect.2.2.2.2.1 x (by simp)).2
  have indents : levelIndent t base = levelIndent c base := by
    funext i
    simp only [levelIndent,mem]
  simpa only [IndentStack,LevelPrefix,Initialized,indents,mem,init] using stack

theorem copy_tail_checked (a : EntryInput) (c : Config) (s : LexState) (count depth : Nat)
    (current : Current a c s count) (stack : IndentStack a c a.scratch count s.base)
    (depthBound : depth ≤ s.base)
    (savedReads : Inputs c [("saved_count@6571",u64 count),("saved_depth@6599",u64 depth)]) :
    ∃ t, Checked lexerS3 a (right snapshot) c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ Current a t s count ∧
      IndentStack a t a.scratch count s.base ∧ SavedSnapshot a t count depth s.base ∧
      Keeps refusalKeep c t ∧ Inputs t [("refusal@6753",u32 0)] := by
  have start : Inputs c (rangeEnv count) := by
    intro nv hm
    have eq := List.mem_singleton.mp hm
    subst nv
    exact current.2.2.2.2.1 _ (by simp)
  let d1 := {c with todo := .stmt (right (right snapshot)) :: c.todo}
  obtain ⟨m1,h1,l1,e1,a1,k1⟩ := pure_checked a copySetup d1 keep (Split.live_todo current.2.1 _)
    keep_params start (copy_setup_exec count)
  have i1 := snapshot_inputs a1 (xs := rangeAfter count) (by simp [rangeAfter,rangeEnv,Symbolic.read,Option.toExcept])
  let d2 := {m1 with todo := .stmt copyLoop :: .stmt refusalSetup :: c.todo}
  obtain ⟨m2,h2,l2,e2,a2,k2⟩ := pure_checked a cursorSetup d2 keep (Split.live_todo l1 _)
    keep_params i1 (cursor_setup_exec count)
  have i2 := snapshot_inputs a2 (xs := copyHeaderEnv 0 count)
    (by simp [rangeAfter,rangeEnv,copyHeaderEnv,Symbolic.read,Option.toExcept])
  have epure : Effect LaserFragment.fn_935 c m2 (fun _ => False) := e1.trans e2
  have kpure : Keeps keep c m2 := k1.trans k2
  have cm2 := current_after_scalar current epure (immutable_trans h1.immutable h2.immutable) (Keeps.state kpure)
  have sm2 := stack_after_pure epure stack
  let d3 := {m2 with todo := .stmt refusalSetup :: c.todo}
  obtain ⟨m3,h3,e3,k3,s3,saved3⟩ := copy_loop_checked a d3 count s.base (Split.live_todo l2 _)
    cm2.1 sm2 i2
  have cm3 := current_after_saved cm2 e3 h3.immutable k3
  have l3 := Split.live_after (Split.live_todo l2 _) e3
  let d4 := {m3 with todo := c.todo}
  have subset : ∀ name ∈ LaserFragment.fn_935.params.flatMap paramNames, name ∈ refusalKeep := by
    simp [LaserFragment.fn_935,paramNames,refusalKeep,keep]
  obtain ⟨t,h4,l4,e4,a4,k4⟩ := pure_checked a refusalSetup d4 refusalKeep (Split.live_todo l3 _)
    subset (by intro nv hm; contradiction) refusal_exec
  have stateSubset : ∀ name ∈ stateKeep, name ∈ refusalKeep := by
    simp [stateKeep,LexState.names,refusalKeep,keep]
  have cm4 := current_after_scalar cm3 e4 h4.immutable (fun name hm => k4 name (stateSubset name hm))
  have kept : Keeps refusalKeep c t := by
    intro name hm
    have inside : name ∈ keep := (List.mem_filter.mp hm).1
    exact (k4 name hm).trans ((k3 name inside).trans (kpure name inside))
  refine ⟨t,?_,(epure.weaken (fun _ h => False.elim h)).trans
      ((e3.weaken (fun _ h => saved_writes_root h)).trans (e4.weaken (fun _ h => False.elim h))),
    cm4,stack_after_pure e4 s3,?_,kept,?_⟩
  · change Checked lexerS3 a (.seq copySetup (.seq (.seq cursorSetup copyLoop) refusalSetup)) c .normal [] t
    exact checked_seq h1 (checked_seq (checked_seq h2 h3) h4)
  · refine ⟨stack_after_pure e4 saved3,depthBound,?_⟩
    intro nv hm
    rw [kept nv.1 (by
      simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
      rcases hm with rfl | rfl <;> simp [refusalKeep,keep])]
    exact savedReads nv hm
  · apply snapshot_inputs a4
    simp [Symbolic.read,Option.toExcept]

#print axioms copy_tail_checked
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
