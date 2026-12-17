
namespace Laser.Machine.Caller
open Lean in
run_cmd do
  for root in [``model_eq0, ``model_eq1] do
    let .thmInfo info ← getConstInfo root | throwError "expected a theorem"
    unless info.value.getUsedConstants.contains ``zeroTest0 do
      throwError "{root} did not use the zero branch theorem"
#print axioms model_eq0
#print axioms model_eq1
end Laser.Machine.Caller

namespace Laser.Machine.Caller

-- Two false generalizations of the branch rule, even for two words.
example : ¬ sameZero (some [.binary .add (.input 0) (.input 1)])
    (some [.binary .bor (.input 0) (.input 1)]) := by
  intro h
  exact (by decide : ¬ ((1#64 ||| 18446744073709551615#64) = 0#64))
    ((h (fun i => if i = 0 then 1 else 18446744073709551615)).mp rfl)

example : ¬ sameZero (some [.sum8 (.input 0)])
    (some [.binary .bor (.input 0) (.input 1)]) := by
  intro h
  exact (by decide : ¬ ((0#64 ||| 1#64) = 0#64))
    ((h (fun i => if i = 0 then 0 else 1)).mp rfl)

-- Exercise the arithmetic limit with eight independent words.
set_option linter.unusedSimpArgs false in
example (a b c d e f g h : Word) :
    BitVec.ofNat 64 (byteTotal a 8 + byteTotal b 8 + byteTotal c 8 + byteTotal d 8 +
      byteTotal e 8 + byteTotal f 8 + byteTotal g 8 + byteTotal h 8) = 0#64 ↔
    a ||| b ||| c ||| d ||| e ||| f ||| g ||| h = 0#64 := by
  simp (disch := simp only [byteTotal]; omega) only [total_zero, Nat.add_eq_zero_iff,
    byteTotal_zero, BitVec.or_eq_zero_iff, and_comm, and_left_comm, and_assoc]

end Laser.Machine.Caller
