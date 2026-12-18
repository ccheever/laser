-- Evaluate independently of the client proof, with a fresh public
-- argument packet at each boundary. -1 signals failure of a command,
-- -2 a rejected constructor and -3 a fallthrough without a return.
open Laser.Edit
def witness (l t r b : Nat) : Option Int := do
  let src : View := ⟨2,15⟩
  let dst : View := ⟨20,60⟩
  let heap : Heap := fun i => if 2 ≤ i ∧ i < 17 then word (0x01020300+i-1) else 99
  let s ← Direct.client0.start [.scalar 5,.scalar 3,.read src,.edit dst] heap
  let made ← Direct.client0.run Prefix.verified.service 5 s
  let .done table := made | return -3
  if table.status != 1 then return -2 else
    let t ← Direct.client1.start [.scalar 5,.scalar 3,.read dst,
      .scalar l,.scalar t,.scalar r,.scalar b,.scalar 0]
      (fun i => if i < 20 then 0 else table.heap i)
    let read ← Direct.client1.run Prefix.verified.service 0 t
    let .done result := read | return -3
    return Int.ofNat result.status

#eval [witness 0 0 1 1, witness 2 1 5 3, witness 0 0 0 3].map
  (fun r => match r with | some n => n | none => -1)
