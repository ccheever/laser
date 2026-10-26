import S4Shape.V2.Prep.RootScalar
import S4Shape.V2.Prep.ResourceRows
import Validator.Showcase.LexerCore.RootStructural.Newline

-- @ref LLP 0002.003#118-s4-the-route — retain the actual structural-newline scalar/guard prefix and construct its original emit admission from S3's checked one-slot credit.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootSplit RootSplit.Structural
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {entry c : Config} {s : LexState} {count finish : Nat}

 theorem root_newline_checkpoint
    (pre : RootPre a entry)
    (reached : Steps lexerS3 steps {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} c)
    (same : c.frame = entry.frame)
    (current : Current a c s count)
    (ordered : s.base ≤ finish) (upper : finish ≤ a.n)
    (finishRead : Inputs c [("end@5725",u64 finish)])
    (credit : Credit a s.ntok (if s.nref = 0 then 1 else 0))
    (pending : c.todo = .stmt newlineYes :: tail) :
    ∃ p n, Steps lexerS3 n c p ∧ p.frame = c.frame ∧ p.state.nextCell = c.state.nextCell ∧ EmitSiteFacts .root a entry p (rootWrites a) := by
  have live := current.2.1
  have maxInput : a.n ≤ 16777214 := current.1.1.1.1
  have startInputs : Inputs c (nlEnv0 s.base finish) := by
    intro nv member
    simp only [nlEnv0,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    · exact finishRead _ (by simp)
    · exact current.2.2.2.2.1 _ (by simp [LexState.values])
  let d1 := {c with todo := .stmt (right newlineYes) :: tail}
  obtain ⟨m1,h1,l1,e1,a1,k1,allocation1⟩ := root_pure_no_allocation a nlArgs d1 keep (Split.live_todo live _) keep_params startInputs (nl_args_exec s.base finish)
  have i1 := symbolic_inputs a1 (xs := nlEnv1 s.base finish) (by simp [nlEnv1,nlEnv0,Hoare.Symbolic.read,Option.toExcept])
  let d2 := {m1 with todo := .stmt (right (right newlineYes)) :: tail}
  obtain ⟨m2,h2,l2,e2,a2,k2,allocation2⟩ := root_pure_no_allocation a nlSub d2 keep (Split.live_todo l1 _) keep_params i1 (nl_sub_exec s.base finish ordered (by omega))
  have i2 := symbolic_inputs a2 (xs := nlEnv2 s.base finish) (by simp [nlEnv2,nlEnv1,nlEnv0,Hoare.Symbolic.read,Option.toExcept])
  let d3 := {m2 with todo := .stmt (right (right (right newlineYes))) :: tail}
  obtain ⟨m3,h3,l3,e3,a3,k3,allocation3⟩ := root_pure_no_allocation a nlGuard d3 keep (Split.live_todo l2 _) keep_params i2 (nl_guard_exec s.base finish (by omega))
  have i3 := symbolic_inputs a3 (xs := nlEnv2 s.base finish) (by simp [nlEnv2,nlEnv1,nlEnv0,Hoare.Symbolic.read,Option.toExcept])
  let d4 := {m3 with todo := .stmt nlCall :: tail}
  obtain ⟨m4,h4,l4,e4,a4,k4,allocation4⟩ := root_pure_no_allocation a nlCol d4 keep (Split.live_todo l3 _) keep_params i3 (nl_col_exec s.base finish)
  have args := symbolic_inputs a4 (xs := [("$callArgument311",u32 6),("$callArgument312",u64 finish),
    ("$callArgument313",u64 finish),("$callArgument318",u64 (finish-s.base+1))])
    (by simp [nlEnv4,nlEnv2,nlEnv1,nlEnv0,Hoare.Symbolic.read,Option.toExcept])
  have epure : Effect LaserFragment.fn_935 c m4 (fun _ => False) := e1.trans (e2.trans (e3.trans e4))
  have kpure : Keeps keep c m4 := k1.trans (k2.trans (k3.trans k4))
  have immutable := immutable_trans h1.immutable (immutable_trans h2.immutable (immutable_trans h3.immutable h4.immutable))
  have ready : Current a m4 s count := current_after_attrs current (epure.weaken (fun _ h => False.elim h)) immutable kpure
  have first := source_seq_step (show c.todo = .stmt (.seq nlArgs (right newlineYes)) :: tail from pending)
  have todo1 : m1.todo = .stmt (right newlineYes) :: tail := by cases h1.segment; assumption
  have second := source_seq_step todo1
  have todo2 : m2.todo = .stmt (right (right newlineYes)) :: tail := by cases h2.segment; assumption
  have third := source_seq_step todo2
  have todo3 : m3.todo = .stmt (right (right (right newlineYes))) :: tail := by cases h3.segment; assumption
  have fourth := source_seq_step todo3
  have path := (Steps.single first).trans (h1.segment.path.trans ((Steps.single second).trans
    (h2.segment.path.trans ((Steps.single third).trans (h3.segment.path.trans ((Steps.single fourth).trans h4.segment.path))))))
  have todo4 : m4.todo = .stmt nlCall :: tail := by cases h4.segment; assumption
  have todo : m4.todo = .stmt (.call [] "emit" [.buffer "toks",.value (.local "$callArgument311"),
    .value (.local "$callArgument312"),.value (.local "$callArgument313"),.value (.local "$callArgument318"),
    .inout (LexState.names "s@5117")] ⟨"lexer.lsr",315,9,[]⟩) :: tail := by simpa only [nlCall_shape] using todo4
  obtain ⟨_,suffix,nonempty,restEq⟩ := root_source_policy pre (reached.trans path) (epure.1.trans same) _ _ _ _ _ todo
  have covered : ∀ addr, TokenRange a s.ntok (if s.nref = 0 then 1 else 0) addr → rootWrites a addr := by
    intro addr wrote
    apply Or.inl
    exact token_subrange (first := 0) (Nat.zero_le _) (by have := credit.1; omega) addr wrote
  refine ⟨m4,_,path,epure.1,allocation4.trans (allocation3.trans (allocation2.trans allocation1)),⟨s,6,finish,finish,finish-s.base+1,(if s.nref = 0 then 1 else 0),
    "$callArgument311","$callArgument312","$callArgument313","$callArgument318",ready.2.2.2.1,
    ready.2.2.2.2.2.1,credit,by decide,Nat.le_refl _,upper,by omega,by omega,
    (fun zero => by simp [zero]),ready.2.2.2.2.1.append.1,?_,?_,?_,?_,?_,covered⟩⟩
  · exact args ("$callArgument311",u32 6) (by simp)
  · exact args ("$callArgument312",u64 finish) (by simp)
  · exact args ("$callArgument313",u64 finish) (by simp)
  · exact args ("$callArgument318",u64 (finish-s.base+1)) (by simp)
  · exact ⟨⟨"lexer.lsr",315,9,[]⟩,tail,suffix,todo,restEq,nonempty⟩

#print axioms root_newline_checkpoint
end S4Shape.Callee
