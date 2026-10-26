import S4Homes.R3.Build
import Validator.Lower.FragmentV1.Simulation.Frames.Context

/-!
[observed] S3's function-substream proofs are unchanged after parameterizing
the executable builder by LoweringOptions. These are syntax-only facts.
-- @ref LLP 0002.003#118-s4-the-route — extract every configured function without a legacy certificate.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe
open Showcase.FragmentV1 FragmentV1Alloc
set_option backward.isDefEq.respectTransparency false

theorem recipeFunctions_member {options : LoweringOptions} {p : Program} {allocation : AllocationCandidate}
    {functions : List Function} {fresh : Nat} {whole : BuildState} {fn : Function}
    (h : recipeFunctions options p allocation functions fresh = .ok whole) (hm : fn ∈ functions) :
    ∃ initial output before after,
      recipeFunctionState options p allocation fn initial = .ok output ∧
      whole.items = before ++ output.items.reverse ++ after ∧
      (∀ node ∈ output.nodes, node ∈ whole.nodes) ∧
      (∀ call ∈ output.calls, call ∈ whole.calls) := by
  induction functions generalizing fresh whole with
  | nil => simp at hm
  | cons first functions ih =>
    cases hh : recipeFunctionState options p allocation first fresh with
    | error e => simp [recipeFunctions, hh, bind, Except.bind] at h
    | ok head =>
      cases ht : recipeFunctions options p allocation functions head.fresh with
      | error e => simp [recipeFunctions, hh, ht, bind, Except.bind] at h
      | ok tail =>
        have he : appendFunction head tail = whole := by
          simpa only [recipeFunctions, hh, ht, bind, Except.bind, pure, Except.pure,
            Except.ok.injEq] using h
        subst whole
        rcases List.mem_cons.mp hm with hfirst | hrest
        · subst fn
          refine ⟨fresh, head, [], tail.items, hh, by simp [appendFunction], ?_, ?_⟩
          · intro node hn; simp [appendFunction, hn]
          · intro call hc; simp [appendFunction, hc]
        · obtain ⟨initial, output, before, after, hf, hi, hn, hc⟩ := ih ht hrest
          refine ⟨initial, output, head.items.reverse++before, after, hf, ?_, ?_, ?_⟩
          · simp only [appendFunction, hi, List.append_assoc]
          · intro node hm; simp [appendFunction, hn node hm]
          · intro call hm; simp [appendFunction, hc call hm]

theorem recipeProgram_member {options : LoweringOptions} {p : Program} {allocation : AllocationCandidate} {whole : BuildState}
    {name : Name} {fn : Function} (h : recipeProgram options p allocation = .ok whole)
    (lookup : p.function name = .ok fn) :
    ∃ initial output before after,
      recipeFunctionState options p allocation fn initial = .ok output ∧
      whole.items = before ++ output.items.reverse ++ after ∧
      (∀ node ∈ output.nodes, node ∈ whole.nodes) ∧
      (∀ call ∈ output.calls, call ∈ whole.calls) := by
  cases rootLookup : p.function p.entry.function with
  | error e => simp [recipeProgram, fromIR, rootLookup, Except.mapError, bind, Except.bind] at h
  | ok root =>
    have lowered : recipeFunctions options p allocation
        (root::p.functions.filter (fun f => f.name != p.entry.function)) 0 = .ok whole := by
      simpa only [recipeProgram, fromIR, rootLookup, Except.mapError,
        bind, Except.bind] using h
    apply recipeFunctions_member lowered
    have hf := Simulation.Frames.lookup_function lookup
    by_cases he : fn.name = p.entry.function
    · have same : fn = root := by
        have hn : name = p.entry.function := hf.2.symm.trans he
        rw [hn, rootLookup] at lookup
        exact (Except.ok.inj lookup).symm
      simp [same]
    · simp [hf.1, he]

#print axioms recipeProgram_member
end Validator.Lower.FragmentV1.S4Homes.Recipe
