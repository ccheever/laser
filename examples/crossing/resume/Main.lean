import Clients
import Guard

open Laser.Edit Laser.Edit.Prefix
namespace Resume

theorem bothCuts (fuel : Nat) (s d : View) (k : Nat) (h : Heap)
    (small : d.len < limit) (src : s.base+s.len < 2^62) (dst : d.base+d.len < 2^62)
    (apart : s.len = 0 ∨ d.len = 0 ∨ s.base+s.len ≤ d.base ∨ d.base+d.len ≤ s.base) :
    Direct.client0.apply connected.service fuel (args s d k) h =
      some (.done (count (action op) s d k h)) :=
  allCuts connected.service provides fuel s d k h small src dst apart

theorem application (fuel : Nat) (s d : View) (k : Nat) (h : Heap)
    (small : d.len < limit) (src : s.base+s.len < 2^62) (dst : d.base+d.len < 2^62)
    (apart : s.len = 0 ∨ d.len = 0 ∨ s.base+s.len ≤ d.base ∨ d.base+d.len ≤ s.base) :
    Direct.client1.apply connected.service fuel (args s d k) h =
      some (.done (observe (action op) s d k h)) :=
  last connected.service provides fuel s d k h small src dst apart
#print axioms application
#print axioms contents
#print axioms bothCuts
end Resume
