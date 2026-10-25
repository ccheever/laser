import Validator.Showcase.LexerCore.RootSnapshot.DeclarationRoot
import Validator.Showcase.LexerCore.RootSnapshot.DeclarationCode

/-! [inferred] The short-circuit preparation calls declaration only on its real arm.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — safe declaration routing and protected root state.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
open Hoare Hoare.Symbolic Structural
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def declarationCall : Stmt := .call ["$callResult123"] "declaration"
  [.buffer "b",.value (.local "$callArgument121"),.value (.local "$callArgument122")] ⟨"lexer.lsr",229,38,[]⟩
def declarationCallBranch : Stmt := .seq declArgs (.seq declarationCall declResult)

theorem declaration_call_branch_checked (a : EntryInput) (helpers : HelperSummaries a)
    (c : Config) (begin finish : Nat) (live : LiveFrame LaserFragment.fn_935 c) (buffers : RootBuffers a c)
    (ordered : begin ≤ finish) (finishBound : finish ≤ a.n) (coords : Inputs c (declArgsEnv begin finish)) :
    ∃ t b, Checked lexerS3 a declarationCallBranch c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (fun _ => False) ∧ Keeps keep c t ∧
      Inputs t [("$shortCircuitResult120",.bool b)] := by
  let d1 := {c with todo := .stmt (.seq declarationCall declResult) :: c.todo}
  obtain ⟨m1,h1,l1,e1,a1,k1⟩ := pure_checked a declArgs d1 keep (Split.live_todo live _)
    keep_params coords (decl_args_exec begin finish)
  have args : Inputs m1 [("$callArgument121",u64 begin),("$callArgument122",u64 finish)] := by
    apply snapshot_inputs a1
    simp [declArgsAfter,declArgsEnv,Symbolic.read,Option.toExcept]
  have buffers1 := root_buffers_after buffers e1.1 e1.2.2.2.2.2.1 h1.immutable
  let d2 := {m1 with todo := .stmt declResult :: c.todo}
  obtain ⟨m2,b,h2,e2,k2,r2⟩ := declaration_call_checked a helpers d2 begin finish (Split.live_todo l1 _)
    buffers1 ordered finishBound args
  have l2 := Split.live_after (Split.live_todo l1 _) e2
  let d3 := {m2 with todo := c.todo}
  obtain ⟨t,h3,l3,e3,a3,k3⟩ := pure_checked a declResult d3 keep (Split.live_todo l2 _)
    keep_params r2 (decl_result_exec b)
  refine ⟨t,b,?_,e1.trans (e2.trans e3),k1.trans ((k2).trans k3),?_⟩
  · exact checked_seq h1 (checked_seq h2 h3)
  · apply snapshot_inputs a3
    simp [Symbolic.read,Option.toExcept]

theorem declaration_prep_checked (a : EntryInput) (helpers : HelperSummaries a)
    (c : Config) (s : LexState) (count indent begin finish : Nat)
    (current : Current a c s count) (indentBound : indent ≤ a.n)
    (ordered : begin ≤ finish) (finishBound : finish ≤ a.n)
    (indentRead : Inputs c [("indent@6095",u64 indent)]) (coords : Inputs c (declArgsEnv begin finish)) :
    ∃ t b, Checked lexerS3 a declPrep c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (fun _ => False) ∧ Keeps keep c t ∧
      Inputs t [("$shortCircuitResult120",.bool b)] ∧ (b = true → 0 < s.depth) := by
  have live := current.2.1
  have buffers := current.1
  have hn : a.n ≤ 16777214 := buffers.1.1.1
  have db : s.depth < 2^64 := by have := current.2.2.2.1.2.2.1; omega
  have ib : indent < 2^64 := by omega
  have start : Inputs c (declEnv0 s.depth indent) := by
    intro nv hm
    simp only [declEnv0,List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl
    · exact current.2.2.2.2.1 _ (by simp [LexState.values])
    · exact indentRead _ (by simp)
  let d1 := {c with todo := .stmt (right declPrep) :: c.todo}
  obtain ⟨m1,h1,l1,e1,a1,k1⟩ := pure_checked a declA d1 keep (Split.live_todo live _)
    keep_params start (decl_a_exec s.depth indent db)
  let d2 := {m1 with todo := .stmt (right (right declPrep)) :: c.todo}
  obtain ⟨m2,h2,l2,e2,a2,k2⟩ := scalar_agree_checked a declB d2 keep (Split.live_todo l1 _)
    keep_params a1 (decl_b_exec s.depth indent ib)
  let d3 := {m2 with todo := .stmt declD :: c.todo}
  obtain ⟨m3,h3,l3,e3,a3,k3⟩ := scalar_agree_checked a declC d3 keep (Split.live_todo l2 _)
    keep_params a2 (decl_c_exec s.depth indent)
  have epure : Effect LaserFragment.fn_935 c m3 (fun _ => False) := e1.trans (e2.trans e3)
  have kpure : Keeps keep c m3 := k1.trans (k2.trans k3)
  have mpure := immutable_trans h1.immutable (immutable_trans h2.immutable h3.immutable)
  have b3 := root_buffers_after buffers epure.1 epure.2.2.2.2.2.1 mpure
  let d4 := {m3 with todo := c.todo}
  let cond := Expr.local "$shortCircuitLeft119"
  let callBranch := declarationCallBranch
  let dp := {d4 with todo := .branch cond callBranch .skip :: d4.todo}
  have hp : Checked lexerS3 a .skip dp .normal [] dp := checked_skip lexerS3 a dp
  have realTest : evalBool dp.frame dp.state cond = .ok (declFlag s.depth indent) := by
    have read := a3 _ _ (decl_c_reads s.depth indent).1
    change (m3.frame.read m3.state "$shortCircuitLeft119" >>= Value.asBool) = .ok (declFlag s.depth indent)
    rw [read]
    rfl
  have coord3 : Inputs d4 (declArgsEnv begin finish) := by
    intro nv hm
    rw [kpure nv.1 (by
      simp only [declArgsEnv,List.mem_cons,List.not_mem_nil,or_false] at hm
      rcases hm with rfl | rfl <;> simp [keep])]
    exact coords nv hm
  have branch : ∃ t b, Checked lexerS3 a (if declFlag s.depth indent then callBranch else .skip) d4 .normal [] t ∧
      Effect LaserFragment.fn_935 d4 t (fun _ => False) ∧ Keeps keep d4 t ∧
      Inputs t [("$shortCircuitResult120",.bool b)] ∧ (b = true → 0 < s.depth) := by
    cases flag : declFlag s.depth indent with
    | false =>
      refine ⟨d4,false,?_,Split.effect_refl (Split.live_todo l3 _),Keeps.refl _ _,?_,by intro h; contradiction⟩
      · simp only [flag,Bool.false_eq_true,↓reduceIte]
        exact checked_skip lexerS3 a d4
      · intro nv hm
        have eq := List.mem_singleton.mp hm
        subst nv
        have read := a3 _ _ (decl_c_reads s.depth indent).2
        simpa only [flag] using read
    | true =>
      obtain ⟨t,b,h,e,k,r⟩ := declaration_call_branch_checked a helpers d4 begin finish (Split.live_todo l3 _)
        b3 ordered finishBound coord3
      refine ⟨t,b,?_,e,k,r,?_⟩
      · simpa only [flag,↓reduceIte] using h
      · intro _
        exact (of_decide_eq_true flag : 0 < s.depth ∧ indent = 0).1
  obtain ⟨t,b,hb,eb,kb,rb,positive⟩ := branch
  have hd : Checked lexerS3 a declD d4 .normal [] t := by
    rw [declD_shape]
    exact checked_ite cond hp realTest hb
  refine ⟨t,b,?_,epure.trans eb,kpure.trans kb,rb,positive⟩
  rw [decl_prep_shape]
  exact checked_seq h1 (checked_seq h2 (checked_seq h3 hd))

#print axioms declaration_prep_checked
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
