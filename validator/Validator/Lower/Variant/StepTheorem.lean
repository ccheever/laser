import Validator.Lower.Variant.StepPool
import Validator.Lower.Variant.StepFunction
import Validator.Lower.Variant.StepPrefixes

/-!
[inferred] The theorem's run fetches the literal Image words from the same
memory as the input/output buffers. No instruction term is a theorem parameter.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — the encoded-word gate.
-/
namespace Validator.Lower.Variant
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency true

/-- [inferred] Conservative bound, charging the shared fuel separately to both loops. -/
def stepBound (a : Showcase.Spec.Args) : Nat := 112*(a.n+2)+43

theorem encoded_refines_fragment (a : Showcase.Spec.Args) (base ret : Addr) (s : Arm64.State)
    (h : Entry a base ret s) :
    ∃ k u t, k ≤ stepBound a ∧ Arm64.run k s = some u ∧ u.pc = ret ∧
      Showcase.exec (a.n+2) Showcase.IdentStep2.program (view s) = some t ∧
      view u = t ∧ u.sp = s.sp ∧ u.x 30 = s.x 30 ∧ LegalRun base ret s k ∧ MemorySafeRunWith a (literalRegion base) s k u := by
  have ha := fragment_arbitrary s.mem a (view s) h.data rfl h.src h.cursor h.out h.line h.lineStart
  have pools := pool_placed s.mem base h.placed
  cases he : Showcase.exec (a.n+2) Showcase.IdentStep2.program (view s) with
  | none => simp [he] at ha
  | some t =>
    obtain ⟨xs,hv,hpc,hlen,hframe,hsafe⟩ := function_path a base (a.n+2) s t h.pc h.out h.data.outNoWrap h.data h.src (by
      change (s.x 1).toNat ≤ a.n
      rw [h.cursor,BitVec.toNat_ofNat]
      have := Nat.mod_le a.p (2^64)
      have := h.data.cursor
      omega) pools.1 pools.2 h.codeNoWrap he
    let v := execList xs s
    have hk := path_keeps base (outputRegion a) xs s hframe
    have hret : v.readX 30 = ret := by
      change v.x 30 = ret
      exact hk.2.trans h.returnAddress
    have hreturn : FramedPath base (outputRegion a) [Arm64.Instr.branchReg 30 true] v := by
      refine ⟨⟨⟨150,by decide⟩,hpc,rfl⟩,outside_refl _ _,trivial⟩
    have hf : FramedPath base (outputRegion a) (xs++[Arm64.Instr.branchReg 30 true]) s := by
      rw [framed_append]
      exact ⟨hframe,hreturn⟩
    have hfetch := framed_fetches a base h.codeNoWrap h.codeOutput _ s h.placed hf
    refine ⟨(xs++[Arm64.Instr.branchReg 30 true]).length,execList (xs++[Arm64.Instr.branchReg 30 true]) s,t,?_,
      run_of_fetches _ _ hfetch,?_,rfl,?_,?_,?_,?_,?_⟩
    · simp only [List.length_append,List.length_cons,List.length_nil,stepBound]
      omega
    · simp only [execList_append,execList_cons,execList_nil,exec_ret]
      exact hret
    · simpa only [execList_append,execList_cons,execList_nil,exec_ret,view_pc] using hv
    · exact (path_keeps base (outputRegion a) _ s hf).1
    · exact (path_keeps base (outputRegion a) _ s hf).2
    · have hout := h.returnOutside
      have hnot : ¬ (codeRegion base).Contains ret := by
        change ¬ (base.toNat ≤ ret.toNat ∧ ret.toNat < base.toNat + 4*Image.intended.length)
        have sizes := Image.sizes
        omega
      apply legal_of_path base ret (outputRegion a) _ s h.codeAligned h.returnAligned h.codeNoWrap hnot hfetch hf
      simp only [execList_append,execList_cons,execList_nil,exec_ret]
      exact hret
    · apply safe_runTraceWith a (literalRegion base) _ s hfetch
      rw [safeWith_append]
      exact ⟨hsafe,by simp [SafePathWith,accesses]⟩

theorem encoded_refines_spec (a : Showcase.Spec.Args) (base ret : Addr) (s : Arm64.State)
    (h : Entry a base ret s) :
    ∃ k u, k ≤ stepBound a ∧ Arm64.run k s = some u ∧ u.pc = ret ∧
      observe u = Showcase.Spec.step s.mem a ∧
      Showcase.IdentStep2.run2 s.mem a = some (observe u) ∧ u.sp = s.sp ∧ u.x 30 = s.x 30 ∧ LegalRun base ret s k ∧ MemorySafeRunWith a (literalRegion base) s k u := by
  obtain ⟨k,u,t,hk,hr,hpc,he,hv,hsp,hlr,hlegal,hsafe⟩ := encoded_refines_fragment a base ret s h
  have ha := fragment_arbitrary s.mem a (view s) h.data rfl h.src h.cursor h.out h.line h.lineStart
  rw [he] at ha
  have ho : observe u = Showcase.Spec.step s.mem a := by
    change Showcase.IdentStep.observe (view u) = _
    rw [hv]
    exact Option.some.inj ha
  refine ⟨k,u,hk,hr,hpc,ho,?_,hsp,hlr,hlegal,hsafe⟩
  rw [ho]
  exact Showcase.IdentStep2.correct s.mem a h.data

#print axioms encoded_refines_fragment
#print axioms encoded_refines_spec
end Validator.Lower.Variant
