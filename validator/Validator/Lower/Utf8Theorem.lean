import Validator.Lower.Utf8Function

/-!
[inferred] Actual encoded-word execution from arbitrary contractual entry state.
No source correctness premise or hand-built instruction is a theorem parameter.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — the encoded UTF-8 refinement gate.
-/
namespace Validator.Lower.Utf8Lower
open Showcase.Utf8Program (Args)
set_option maxRecDepth 16384
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def stepBound (a : Args) : Nat := 88*(a.n/64+1)+108

theorem encoded_refines_fragment (readable : Addr → Prop) (a : Args)
    (base ret : Addr) (s : Arm64.State) (h : Entry readable a base ret s) :
    ∃ k u t, k ≤ stepBound a ∧ Arm64.run k s = some u ∧ u.pc = ret ∧
      Showcase.FragmentExt.exec (a.n/64+1) Showcase.Utf8Program.program (Utf8Layer.view s) = some t ∧
      Utf8Layer.view u = t ∧ u.x 0 = t.x 0 ∧
      u.sp = s.sp ∧ u.x 30 = s.x 30 ∧ Utf8Layer.ABIFrame s u ∧ u.mem = s.mem ∧
      LegalRun base ret s k ∧ MemorySafeRun readable a base s k := by
  obtain ⟨t,he⟩ := source_terminates a (Utf8Layer.view s) h.data.noWrap h.src h.length
  obtain ⟨xs,hv,hpc,hlen,hg⟩ := function_path a base s t h.pc h.codeNoWrap h.data.noWrap
    (pool_placed s.mem base h.placed) h.src h.length he
  let v := execList xs s
  have hat := Utf8Layer.certified_mono _ _ xs s hg (by intros i u hh; exact hh.1)
  have hk := path_keeps base xs s hat
  have hret : v.readX 30 = ret := by
    change v.x 30 = ret
    exact (hk.1.2.1 30 (by decide)).trans h.returnAddress
  have hreturn : Utf8Layer.Certified (Good a base) [.branchReg 30 true] v := by
    apply singleton_good a base h.codeNoWrap 195 _ rfl (by decide) v hpc
  let path := xs ++ [.branchReg 30 true]
  let u := execList path s
  have hp : Utf8Layer.Certified (Good a base) path s :=
    (Utf8Layer.certified_append _ _ _ _).mpr ⟨hg,hreturn⟩
  have hpa := Utf8Layer.certified_mono _ _ path s hp (by intros i u hh; exact hh.1)
  have hf := path_fetches base path s h.placed hpa
  have hkeeps := path_keeps base path s hpa
  have hfinal : u.pc = ret := by
    change (execList (xs++[.branchReg 30 true]) s).pc = ret
    rw [execList_append]
    exact hret
  have hview : Utf8Layer.view u = t := by
    change Utf8Layer.view (execList (xs++[.branchReg 30 true]) s) = t
    rw [execList_append]
    exact hv
  have hsafe := path_safety readable a h.data base ret s path h.placed h.codeAligned h.returnAligned
    h.codeNoWrap h.returnOutside hp hfinal
  refine ⟨path.length,u,t,?_,run_of_fetches path s hf,hfinal,he,hview,?_,
    hkeeps.1.1,hkeeps.1.2.1 30 (by decide),hkeeps.1,hkeeps.2,hsafe.1,hsafe.2⟩
  · simp only [path,List.length_append,List.length_cons,List.length_nil,stepBound]
    omega
  · exact congrArg (fun t : Showcase.State => t.x 0) hview

#print axioms encoded_refines_fragment
end Validator.Lower.Utf8Lower
