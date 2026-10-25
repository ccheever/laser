import Validator.S3.Source
import Validator.Lower.FragmentV1.Interface

/-!
[inferred] MachineEntry identifies region bytes rather than the entire memory
function. Preserve that public boundary when connecting canonical raw ingress.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — arbitrary memory outside the contractual regions.
-/
namespace Validator.S3
open Showcase.FragmentV1 Showcase.FragmentV1.Lexer Lower.FragmentV1
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

theorem input_contract_of_regions (a : EntryInput) (m n : Mem)
    (hc : InputContract lexerS3 a m)
    (same : ∀ r ∈ entryRegions lexerS3 a, ∀ addr, r.Contains addr → n addr = m addr) :
    InputContract lexerS3 a n := by
  have sourceMember : (⟨"b", .source, a.source, a.n+64, 1, false⟩ : Region) ∈
      entryRegions lexerS3 a := by exact List.mem_append_left _ (List.mem_cons_self)
  have sourceNoWrap := (hc.2.2.2.2.2.2.1 _ sourceMember).1
  have source (j : Nat) (hj : j < a.n+64) :
      n (a.source + BitVec.ofNat 64 j) = m (a.source + BitVec.ofNat 64 j) := by
    apply same _ sourceMember
    have add : (a.source + BitVec.ofNat 64 j).toNat = a.source.toNat+j := by
      simp only [BitVec.toNat_add, BitVec.toNat_ofNat]
      have nowrap : a.source.toNat + (a.n+64) ≤ 2^64 := sourceNoWrap
      rw [Nat.mod_eq_of_lt (by omega : j < 2^64), Nat.mod_eq_of_lt (by omega)]
    change a.source.toNat ≤ _ ∧ _ < a.source.toNat + (a.n+64)
    rw [add]; omega
  refine ⟨hc.1, hc.2.1, hc.2.2.1, hc.2.2.2.1, ?_, ?_,
    hc.2.2.2.2.2.2.1, hc.2.2.2.2.2.2.2.1, hc.2.2.2.2.2.2.2.2.1, ?_⟩
  · have eq : (List.range a.n).map (fun j => n (a.source + BitVec.ofNat 64 j)) =
        (List.range a.n).map (fun j => m (a.source + BitVec.ofNat 64 j)) := by
      apply List.map_congr_left
      intro j hj
      exact source j (by have := List.mem_range.mp hj; omega)
    rw [eq]; exact hc.2.2.2.2.1
  · intro j hj
    rw [source _ (by omega)]
    exact hc.2.2.2.2.2.1 j hj
  · have pools := hc.2.2.2.2.2.2.2.2.2
    simp only [poolsMatch, Bool.and_eq_true, List.all_eq_true] at pools ⊢
    refine ⟨pools.1, ?_⟩
    intro pool member
    have matched := pools.2 pool member
    cases found : a.pools.find? (·.name == pool.name) with
    | none => simp only [found, Bool.false_eq_true] at matched
    | some placement =>
      simp only [found, List.all_eq_true] at matched ⊢
      intro pair hp
      have regionMember : (⟨pool.name, .constant, placement.base,
          pool.bytes.length, pool.alignment, false⟩ : Region) ∈ entryRegions lexerS3 a := by
        apply List.mem_append_right
        apply List.mem_filterMap.mpr
        exact ⟨pool, member, by simp only [found, Option.map_some]⟩
      have bound : pair.2 < pool.bytes.length := by
        have := List.mem_zipIdx hp
        omega
      have nowrap := (hc.2.2.2.2.2.2.1 _ regionMember).1
      have add : (placement.base + BitVec.ofNat 64 pair.2).toNat = placement.base.toNat+pair.2 := by
        simp only [BitVec.toNat_add, BitVec.toNat_ofNat]
        change placement.base.toNat + pool.bytes.length ≤ 2^64 at nowrap
        rw [Nat.mod_eq_of_lt (by omega : pair.2 < 2^64), Nat.mod_eq_of_lt (by omega)]
      have eq := same _ regionMember (placement.base + BitVec.ofNat 64 pair.2) (by
        change placement.base.toNat ≤ _ ∧ _ < placement.base.toNat+pool.bytes.length
        rw [add]; omega)
      simpa only [eq] using matched pair hp

/-- Source locals, continuations and initialized bits do not depend on bytes
outside the public regions; ingress can therefore use the caller's IR memory. -/
theorem stateRel_with_memory (p : Program) (image : Image) (a : EntryInput)
    (ir : Config) (s : FragmentV1Machine.State) (m : Mem)
    (h : StateRel p image a ir s)
    (same : ∀ r ∈ entryRegions p a, r.role ≠ .frames →
      ∀ addr, r.Contains addr → ir.state.mem addr = m addr) :
    StateRel p image a {ir with state := {ir.state with mem := m}} s := by
  exact { h with publicMemory := fun r hr role addr ha =>
    (h.publicMemory r hr role addr ha).trans (same r hr role addr ha) }

end Validator.S3
