import Derive.Cert

namespace Derive.Json.Proofs

/-- Reusable packed OR reduction, including the flag entering the block.
This is the extra library bridge identified by the Sol statement review.
The list and mask may be produced by any kernel. -/
def packedOrStatement : Prop :=
  ∀ (α : Type) (xs : List α) (flag : α → Bool) (enter : Bool) (m : Bulk.Mask),
    ∀ (hlen : xs.length = 64),
    (∀ i, (hi : i < 64) → m.getLsbD i = flag (xs[i]'(by omega))) →
    xs.foldl (fun b x => b || flag x) enter = (enter || (m != 0))

end Derive.Json.Proofs
