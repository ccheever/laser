-- @ref LLP 0049.017.010.003#a-ranked-rule-at-loop-headers
import Distance
namespace ArmBlock.Path
open Laser.Portable

-- Use the address lemma once. Reducing load, guard and option
-- before substituting the address duplicates arithmetic in the kernel.
theorem readStep {ops : Code} {cuts : List Nat} {post : Post}
    {fuel : Nat} {e : Env} {pc : Nat} {s : State} {log : Writes}
    (d a : Nat) (off : Addr) {p x : Nat}
    (positive : fuel ≠ 0) (atPc : ops[pc]?.join = some (.act (.load d a off)))
    (move : pc ∉ cuts) (clear : s.result = none)
    (addr : off.get s (s.r a) = p) (align : p%4 = 0)
    (inside : p < 18446744073709551616) (read : e.read p = some x)
    : wp ops cuts post fuel true e pc s log ↔
      wp ops cuts post (fuel-1) true e (pc+1) (s.set d (W x)) log := by
  cases fuel
  case zero => contradiction
  have ok : e.load s p = some (W x) := by
    simp [Env.load,clear,guard,align,inside,read]
  rw [wp,atPc]
  simp [move,step,change,ordinary,ArmBlock.next,exec,addr,ok]

#print axioms readStep
end ArmBlock.Path
