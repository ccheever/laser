-- @ref LLP 0049.012.004#revision — the live implementation, ordering
-- and packet numbering do not occur in either specification.
namespace Laser.Machine.Caller

theorem replaced_count (xs : List Word) (small : xs.length < 2^32)
    (rows : xs.length % 4 = 0) :
    (Current.M_read.F_pair (xs.length+1) xs).map BitVec.toNat =
      some (xs.map (ones 64)).sum := by
  rw [Current.M_read.F_pair.agrees]
  exact (exact_counts xs small rows).1

theorem replaced_checksum (xs : List Word) (a b which : Word)
    (small : xs.length < 2^32) (even : xs.length % 2 = 0) :
    Current.M_read.F_checksum (xs.length+1) xs a b which =
      some (if which = 0 then (checksum a b xs).1 else (checksum a b xs).2) := by
  rw [Current.M_read.F_checksum.agrees]
  exact checksum_result xs a b which small even

#print axioms replaced_count
#print axioms replaced_checksum
end Laser.Machine.Caller
