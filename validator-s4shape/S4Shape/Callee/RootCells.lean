import S4Shape.Callee.Local

/-!
[observed] Scalar ownership and root partitions are independent in the repaired
entry relation. The old root/cell coincidence and mismatch lemmas are retired.
-- @ref LLP 0002.003#118-s4-the-route — retain borrow alias partitions without coupling root identities to scalar storage.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

theorem inout_alias_partitions (entries : EntryPair fn vn visible c d)
    (borrow : Param.inout names ∈ fn.params) (mx : x ∈ names) (my : y ∈ names)
    (bx : c.frame.binding x = .ok b) (by_ : c.frame.binding y = .ok e)
    (vx : d.frame.binding x = .ok b') (vy : d.frame.binding y = .ok e') :
    (b.cell = e.cell ↔ b'.cell = e'.cell) ∧ (b.root = e.root ↔ b'.root = e'.root) :=
  entries.aliases names borrow x mx y my b e b' e' bx by_ vx vy

#print axioms inout_alias_partitions
end S4Shape.Callee
