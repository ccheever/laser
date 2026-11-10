import Derive.Cert

/-! [inferred] The packed Boolean reduction bridge requested by D1's review.
The entering flag makes the lemma apply to sticky state carried across blocks.
-- @ref LLP 0006.043#33-the-certificate-a-small-object-to-find-finite-obligations-to-check — reusable finite reduction bridge
-/
namespace Derive

/-- (k) OR over packed lanes, with an entering sticky flag. -/
def packedOrStatement : Prop :=
  ∀ (α : Type) (f : α → Bool) (blk : Vector α 64) (entering : Bool),
    blk.toList.foldl (fun flag a => flag || f a) entering =
      ((Bulk.pack f blk != 0) || entering)

end Derive
