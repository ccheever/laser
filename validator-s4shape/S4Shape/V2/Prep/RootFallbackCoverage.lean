import S4Shape.V2.Prep.RootSnapshotBlocks

-- @ref LLP 0002.003#118-s4-the-route — cover the declaration-recovery fallback newline using the actual S3 scalar prefix and original emit admission.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootSplit RootSplit.Structural RootSplit.Snapshot
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 5000000
set_option maxRecDepth 32768
set_option linter.unusedSimpArgs false

theorem root_fallback_covered (a : EntryInput) (_helpers : HelperSummaries a)
    (c : Config) (s : LexState) (pre : RootPre a entry)
    (source : RootSourceAt entry {c with todo := .stmt fallbackNewline :: c.todo}) (count paid : Nat)
    (current : Current a c s count) (stack : IndentStack a c a.scratch count paid)
    (credit : Credit a s.ntok 1) :
    ∃ t, Checked lexerS3 a fallbackNewline c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ Current a t (emitted s) count ∧
      IndentStack a t a.scratch count paid ∧ KeepRest c t ∧
      RootCoveredPath a entry {c with todo := .stmt fallbackNewline :: c.todo} t := by
  have start : Inputs c (fb0 s.base) := by
    intro nv hm
    have eq := List.mem_singleton.mp hm
    subst nv
    exact current.2.2.2.2.1 _ (by simp [LexState.values])
  let d1 := {c with todo := .stmt (right fallbackNewline) :: c.todo}
  obtain ⟨m1,h1,l1,e1,a1,k1,cov1⟩ := root_pure_covered (entry := entry) a fbA d1 keep (Split.live_todo current.2.1 _)
    keep_params start (fb_a_exec s.base)
  have i1 := snapshot_inputs a1 (xs := fb1 s.base) (by simp [fb1,fb0,Symbolic.read,Option.toExcept])
  let d2 := {m1 with todo := .stmt (right (right fallbackNewline)) :: c.todo}
  obtain ⟨m2,h2,l2,e2,a2,k2,cov2⟩ := root_pure_covered (entry := entry) a fbB d2 keep (Split.live_todo l1 _)
    keep_params i1 (fb_b_exec s.base)
  have i2 := snapshot_inputs a2 (xs := fb2 s.base) (by simp [fb2,fb1,fb0,Symbolic.read,Option.toExcept])
  let d3 := {m2 with todo := .stmt fbCall :: c.todo}
  obtain ⟨m3,h3,l3,e3,a3,k3,cov3⟩ := root_pure_covered (entry := entry) a fbC d3 keep (Split.live_todo l2 _)
    keep_params i2 (fb_c_exec s.base)
  have args := snapshot_inputs a3 (xs := [("$callArgument162",u32 6),("$callArgument163",u64 s.base),
    ("$callArgument164",u64 s.base),("$callArgument165",u64 1)])
    (by simp [fb3,fb2,fb1,fb0,Symbolic.read,Option.toExcept])
  have epure : Effect LaserFragment.fn_935 c m3 (fun _ => False) := e1.trans (e2.trans e3)
  have kpure : Keeps keep c m3 := k1.trans (k2.trans k3)
  have immutable := immutable_trans h1.immutable (immutable_trans h2.immutable h3.immutable)
  have cm3 := current_after_scalar current epure immutable (Keeps.state kpure)
  have sm3 := stack_after_attrs current.1 (epure.weaken (fun _ h => False.elim h)) stack
  have first := source_seq_step (c := {c with todo := .stmt fallbackNewline :: c.todo})
    (show ( {c with todo := .stmt fallbackNewline :: c.todo} : Config).todo = .stmt (.seq fbA (right fallbackNewline)) :: c.todo from rfl)
  have second := source_seq_step (show m1.todo = .stmt (right fallbackNewline) :: c.todo from normal_todo h1)
  have third := source_seq_step (show m2.todo = .stmt (right (right fallbackNewline)) :: c.todo from normal_todo h2)
  have prefix_ : RootCoveredPath a entry {c with todo := .stmt fallbackNewline :: c.todo} m3 :=
    (root_covered_todo_step (Split.live_todo current.2.1 _) first).trans (cov1.trans
      ((root_covered_todo_step l1 second).trans (cov2.trans ((root_covered_todo_step l2 third).trans cov3))))
  let d4 := {m3 with todo := c.todo}
  have callEq : {d4 with todo := .stmt fbCall :: d4.todo} = m3 := Split.restore_todo (normal_todo h3)
  have callSource : RootSourceAt entry {d4 with todo := .stmt fbCall :: d4.todo} := by
    rw [callEq]
    exact source.after prefix_
  obtain ⟨t,h4,e4,s4,p4,credit4,reads4,emitCov⟩ := root_emit_call_covered pre d4 s
    (by simpa only [fb_call_shape] using callSource) (current_todo cm3 _) args credit
    (by decide) (by omega) current.2.2.2.1.2.2.2.2.1 (by omega) (by omega) (by intro _; omega)
  have call : Checked lexerS3 a fbCall d4 .normal [] t := by rw [fb_call_shape]; exact h4
  have outputBound : s.ntok+(if s.nref = 0 then 1 else 0) ≤ 2*a.n+1 := by have := credit4.1; omega
  refine ⟨t,?_,(epure.weaken (fun _ h => False.elim h)).trans
      (e4.weaken (fun _ h => token_writes_root outputBound h)),
    current_after_emit cm3 e4 h4.immutable s4 p4 reads4,
    stack_after_token cm3.1 e4 p4.1 sm3,?_,?_⟩
  · rw [fb_shape]
    exact checked_seq h1 (checked_seq h2 (checked_seq h3 call))
  · exact kpure.rest.trans (fun name _ ne => reads4 name ne)
  · have emitCov' : RootCoveredPath a entry m3 t := by simpa only [← fb_call_shape,callEq] using emitCov
    exact prefix_.trans emitCov'


#print axioms root_fallback_covered
end S4Shape.Callee
