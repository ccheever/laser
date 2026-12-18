-- @ref LLP 0050.001.008#what-would-count-as-evidence
import Calls
namespace ArmBlock.Link
open Laser.Portable
set_option maxRecDepth 8192

-- Include RET. Counting is a restriction of the existing narrow
-- execution, with the same fetch, transition and fault rules.
def count (code : Path.Code) (e : Env) : Nat → Nat → State → Option (Nat × State)
  | 0, _, _ => none
  | n+1, pc, s => do
    let op ← code[pc]?.join
    if op = .ret then return (n,s)
    let (k,t) ← next e pc s op
    count code e n k t

theorem counted {ws e n pc s left t}
    (h : count (Path.decodeAll ws) e n pc s = some (left,t)) :
    ∃ k, Runs ws e pc s k t ∧ fetch ws k = some .ret := by
  induction n generalizing pc s with
  | zero => contradiction
  | succ n ih =>
    rw [count,Path.lookup] at h
    obtain ⟨op,f,step⟩ := Option.bind_eq_some_iff.mp h
    by_cases ret : op = .ret
    · subst op
      simp at step
      exact ⟨_,by rw [← step.2]; exact .same,f⟩
    simp only [ret,ite_false] at step
    obtain ⟨⟨j,u⟩,go,last⟩ := Option.bind_eq_some_iff.mp step
    obtain ⟨_,path,stop⟩ := ih last
    exact ⟨_,.step f go path,stop⟩

-- A concrete narrow entry state. No read access to caller storage.
def outputOnly (a : LinkedEntry) (p : Nat) : Env := ⟨a.origin,fun _ => none,p⟩

def FitsBudget (a : LinkedEntry) (outReg limit : Nat) :=
  ∀ (s : State) (p : Nat), s.r outReg = p → s.result = none → p%4 = 0 →
    p+4 ≤ 18446744073709551616 →
    (count (Path.decodeAll a.words) (outputOnly a p) limit 0 s).isSome = true

#print axioms counted
end ArmBlock.Link
