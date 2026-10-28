import S6.LexSpans.DeclarationBranch

/-!
[inferred] Actual short-circuit declaration predicate paired with its frozen IR
preparation; the helper is applied only when depth and indent select its arm.
-- @ref LLP 0002.003.001#8-the-s6-pilot — root declaration discriminator.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
open RootSplit.Snapshot RootSplit.Structural
open RootSplit
set_option maxRecDepth 32768
set_option maxHeartbeats 14000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def declarationLeft : Surface.Expr := .binary .andThen
  (.binary .gt (.field "s" "depth") (.num .size 0)) (.binary .eq (.var "indent") (.num .size 0))
def declarationCondition : Surface.Expr := .binary .andThen declarationLeft
  (.call "declaration" [.var "b",.var "pos",.var "end"])

theorem declaration_left_source (view : RootView a c source s count) (indentBound : indent ≤ a.n)
    (indentSource : machineRead source.context source.loans "indent" = .ok (Val.nat .size indent)) :
    ExprPath fullLayouts fullProgram declarationLeft source (.bool (declFlag s.depth indent)) source := by
  have hn : a.n ≤ 16777214 := view.ir.1.1.1.1
  have db : s.depth < 2^64 := by have := view.ir.2.2.2.1.2.2.1; omega
  have depth := ExprPath.nat_binary (layouts := fullLayouts) (p := fullProgram) (op := .gt)
    (ExprPath.field (state_read view.fields (by rfl : getField (.record (stateFields s)) "depth" = .ok (Val.nat .size s.depth))))
    (ExprPath.num (k := .size) (n := 0) (by decide)) rfl rfl db (by decide) rfl
  have eq := nat_eq (layouts := fullLayouts) (p := fullProgram) (ExprPath.var indentSource)
    (ExprPath.num (k := .size) (n := 0) (by decide)) (by change indent < 2^64; omega) (by decide)
  simpa only [declarationLeft,declFlag,Bool.decide_and,Bool.beq_eq_decide_eq,Val.nat,IntTy.width,
    Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt db,Nat.zero_mod,BitVec.toNat_zero] using ExprPath.andThen depth eq

theorem declaration_prep_joint (a : EntryInput) (helpers : Joint.HelpersReady)
    (c : Config) (s : LexState) (count indent begin finish : Nat)
    (view : RootView a c source s count) (indentBound : indent ≤ a.n)
    (ordered : begin ≤ finish) (finishBound : finish ≤ a.n)
    (indentSource : machineRead source.context source.loans "indent" = .ok (Val.nat .size indent))
    (posSource : machineRead source.context source.loans "pos" = .ok (Val.nat .size begin))
    (endSource : machineRead source.context source.loans "end" = .ok (Val.nat .size finish))
    (indentRead : Inputs c [("indent@6095",u64 indent)]) (coords : Inputs c (declArgsEnv begin finish)) :
    ∃ t b, Checked lexerS3 a declPrep c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (fun _ => False) ∧ Keeps keep c t ∧
      Inputs t [("$shortCircuitResult120",.bool b)] ∧ (b = true → 0 < s.depth) ∧
      ExprPath fullLayouts fullProgram declarationCondition source (.bool b) source := by
  have current := view.ir
  have sourceLeft := declaration_left_source view indentBound indentSource
  have live := view.ir.2.1
  have buffers := view.ir.1
  have hn : a.n ≤ 16777214 := buffers.1.1.1
  have db : s.depth < 2^64 := by have := view.ir.2.2.2.1.2.2.1; omega
  have ib : indent < 2^64 := by omega
  have start : Inputs c (declEnv0 s.depth indent) := by
    intro nv hm
    simp only [declEnv0,List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl
    · exact view.ir.2.2.2.2.1 _ (by simp [LexState.values])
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
  have current3 := current_after_scalar view.ir epure mpure (Keeps.state kpure)
  have consumed3 : Inputs m3 [("consumed@5293",u64 a.n)] := by
    intro pair member
    cases List.mem_singleton.mp member
    rw [kpure _ (by simp [keep])]
    exact view.irConsumed _ (by simp)
  have view3 := view.pure_ir current3 consumed3
    (funext fun addr => (epure.2.2.2.2.1 addr (by simp)).1)
    (funext fun addr => (epure.2.2.2.2.1 addr (by simp)).2)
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
      Inputs t [("$shortCircuitResult120",.bool b)] ∧ (b = true → 0 < s.depth) ∧
      ExprPath fullLayouts fullProgram declarationCondition source (.bool b) source := by
    cases flag : declFlag s.depth indent with
    | false =>
      refine ⟨d4,false,?_,Split.effect_refl (Split.live_todo l3 _),Keeps.refl _ _,?_,(by intro h; contradiction),?_⟩
      · simp only [flag,Bool.false_eq_true,↓reduceIte]
        exact checked_skip lexerS3 a d4
      · intro nv hm
        have eq := List.mem_singleton.mp hm
        subst nv
        have read := a3 _ _ (decl_c_reads s.depth indent).2
        simpa only [flag] using read
      · exact ExprPath.shortStop (by simpa only [flag] using sourceLeft) (Or.inl rfl) rfl
    | true =>
      obtain ⟨t,b,h,e,k,r,callSource⟩ := declaration_branch_joint helpers
        (view3.with_todo (todo := d4.todo))
        ordered finishBound coord3 posSource endSource
      refine ⟨t,b,?_,e,k,r,?_,?_⟩
      · simpa only [flag,↓reduceIte] using h
      · intro _
        exact (of_decide_eq_true flag : 0 < s.depth ∧ indent = 0).1
      · exact ExprPath.shortNext (by simpa only [flag] using sourceLeft) callSource (Or.inl rfl) rfl
  obtain ⟨t,b,hb,eb,kb,rb,positive,sourcePath⟩ := branch
  have hd : Checked lexerS3 a declD d4 .normal [] t := by
    rw [declD_shape]
    exact checked_ite cond hp realTest hb
  refine ⟨t,b,?_,epure.trans eb,kpure.trans kb,rb,positive,sourcePath⟩
  rw [decl_prep_shape]
  exact checked_seq h1 (checked_seq h2 (checked_seq h3 hd))


#print axioms declaration_prep_joint
end S6.LexSpans
