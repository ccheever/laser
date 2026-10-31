import SDscan.ScanSpec
import Validator.Showcase.ScanLemmas

/-! [inferred] Least-boundary and padding arithmetic used by this physical row.
The vector loop scans to the LF sentinel before clamping to the scalar limit.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve the bounded scalar result.
-/
namespace SDscan.Split.InlineIdent.Helper
open Validator Showcase ScanSpec
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false

theorem least_unique (keep : Nat → Bool) (start limit left right : Nat)
    (a : LeastBoundary keep start limit left) (b : LeastBoundary keep start limit right) :
    left = right := by
  rcases a with ⟨al,au,ap,af⟩
  rcases b with ⟨bl,bu,bp,bf⟩
  by_cases equal : left = right
  · exact equal
  · rcases Nat.lt_or_gt_of_ne equal with lt | gt
    · have yes := bp left al lt
      have no := af (by omega)
      simp_all
    · have yes := ap right bl gt
      have no := bf (by omega)
      simp_all

theorem least_clamp (keep : Nat → Bool) (start limit n result : Nat)
    (startLimit : start ≤ limit) (limitN : limit ≤ n)
    (least : LeastBoundary keep start n result) :
    LeastBoundary keep start limit (min result limit) := by
  rcases least with ⟨lower,upper,before,boundary⟩
  refine ⟨by omega,by omega,?_,?_⟩
  · intro i lowerBound upperBound
    exact before i lowerBound (by omega)
  · intro inside
    have same : min result limit = result := by omega
    rw [same]
    exact boundary (by omega)

theorem scan_least (keep : Nat → Bool) (start n : Nat) (bound : start ≤ n)
    (sentinel : keep n = false) :
    LeastBoundary keep start n (Spec.scan keep (n-start) start) ∧
      keep (Spec.scan keep (n-start) start) = false := by
  have length : start+(n-start) = n := by omega
  have limits := scan_bounds keep (n-start) start
  have stopped := scan_boundary keep (n-start) start (by rw [length]; exact sentinel)
  exact ⟨⟨limits.1,by omega,scan_before keep (n-start) start,fun _ => stopped⟩,stopped⟩

theorem ident_lf (next : Byte) : Spec.continues 10 next = false := by
  rfl

theorem ident_sentinel (memory : Mem) (source : Addr) (n : Nat)
    (padding : byteAt memory source n = 10) : identKeep memory source n = false := by
  unfold identKeep
  rw [padding]
  exact ident_lf _

theorem mask_zero_iff (keep : Nat → Bool) : boundaryMask keep = 0 ↔
    ∀ i, i < 16 → keep i = true := by
  constructor
  · intro zero i bound
    have bit := boundaryMask_bits keep (4*i) (by omega)
    rw [zero] at bit
    have quotient : 4*i/4 = i := by omega
    simpa [quotient] using bit.symm
  · intro all
    apply BitVec.eq_of_getLsbD_eq
    intro j bound
    rw [boundaryMask_bits keep j bound,all (j/4) (by omega)]
    simp [bound]

theorem zero_progress (keep : Nat → Bool) (cursor finish : Nat)
    (before : cursor ≤ finish) (stop : keep finish = false)
    (zero : boundaryMask (fun i => keep (cursor+i)) = 0) : cursor+16 ≤ finish := by
  have all := (mask_zero_iff _).mp zero
  by_cases progress : cursor+16 ≤ finish
  · exact progress
  · have yes := all (finish-cursor) (by omega)
    have sum : cursor+(finish-cursor) = finish := by omega
    rw [sum,stop] at yes
    contradiction

theorem block_distance (keep : Nat → Bool) (cursor finish : Nat)
    (before : cursor ≤ finish)
    (yes : ∀ i, cursor ≤ i → i < finish → keep i = true)
    (stop : keep finish = false) :
    ((boundaryMask (fun i => keep (cursor+i))).ctz >>> 2).toNat = min 16 (finish-cursor) := by
  obtain ⟨initialBytes,boundary⟩ := block_prefix keep cursor finish before yes stop
  exact mask_distance _ _ (by omega) initialBytes boundary

theorem load_extent (cursor n : Nat) (cursorN : cursor ≤ n) :
    cursor+16 ≤ n+64 ∧ (cursor+1)+16 ≤ n+64 := by omega

#print axioms scan_least
#print axioms block_distance
end SDscan.Split.InlineIdent.Helper
