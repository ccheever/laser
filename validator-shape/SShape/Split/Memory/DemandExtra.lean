import SShape.Split.Memory.DemandSound

-- @ref LLP 0002.003#34-producers — separate actual LR payloads from ordinary definition masks and check all actual call continuations.
namespace SShape.Split.Memory.Demand
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem mapped_no_link (candidate : Option (List Nat × List Nat)) (uses defs : List Nat)
    (checked : candidate.map (fun (u,d) => (u.filter (· != 30),d.filter (· != 30))) = some (uses,defs)) : 30 ∉ defs := by
  cases found : candidate with
  | none => simp only [found,Option.map_none] at checked; contradiction
  | some pair =>
    obtain ⟨u,d⟩ := pair
    simp only [found,Option.map_some,Option.some.injEq,Prod.mk.injEq] at checked
    rw [←checked.2]
    simp

def returnUses (r : Reg) (ret : Bool) : List Nat :=
  if r = 30 ∧ ret = true then [] else (SPromote.Static.register r).filter (· != 30)

theorem return_effects : ∀ r : Reg, ∀ ret : Bool,
    effects (.branchReg r ret) = some (returnUses r ret,[]) := by decide +kernel

theorem effects_no_link (word : Instr) (uses defs : List Nat) (checked : effects word = some (uses,defs)) : 30 ∉ defs := by
  cases word <;> try (unfold effects at checked; exact mapped_no_link _ _ _ checked)
  case branch link off =>
    cases link with
    | false =>
      unfold effects at checked
      exact mapped_no_link _ _ _ checked
    | true =>
      change some ([],[]) = some (uses,defs) at checked
      simp only [Option.some.injEq,Prod.mk.injEq] at checked
      rw [←checked.2]
      simp
  case branchReg r ret =>
    rw [return_effects r ret] at checked
    simp only [Option.some.injEq,Prod.mk.injEq] at checked
    rw [←checked.2]
    simp

theorem definitions_no_link (i : Nat) (bound : i < 4419) : 30 ∉ (row i).defs := by
  cases inside : interior i with
  | true =>
    have all := (fields i bound).1
    simp only [expectedEffects,inside,↓reduceIte,Option.some.injEq,Prod.mk.injEq] at all
    rw [←all.2]
    simp
  | false =>
    by_cases normal : special i = false
    · exact effects_no_link _ _ _ (ordinary_effects i bound inside normal)
    · have cases : i = 76 ∨ i = 1844 ∨ i = 3362 ∨ i = 3390 ∨ i = 3934 := by
        have present : special i = true := Bool.eq_true_of_ne_false normal
        simpa [special] using present
      rcases cases with rfl | rfl | rfl | rfl | rfl <;> decide +kernel

def callCheck (i : Nat) : Bool :=
  (match Certificate.source i with
    | .branch true _ => decide (i+1 ∈ proposal.calls)
    | _ => true) &&
  (if interior i then true else (row i).next.all (fun j => !interior j))

def callChunk (n : Nat) : Bool :=
  (List.range (min 64 (4419-64*n))).all (fun j => callCheck (64*n+j))

end SShape.Split.Memory.Demand
