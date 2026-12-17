-- @ref LLP 0049.006#proposal — one source model for both conventions.
namespace Offsets
open Proof Laser.Values Arm
set_option maxHeartbeats 6000000
set_option maxRecDepth 6000

def action := K.seq [K.read 9 0 (K.var 8), K.set 10 (K.var 9),
  K.store 1 (K.var 8) (K.var 6), K.read 11 2 (K.var 8),
  K.set 12 (K.var 11), K.set 6 (K.plus (K.var 6) (K.plus (K.var 10) (K.var 12)))]
def finish := K.seq [K.ret (K.var 6)]
def limit (a : Args) := min (a 0).len (min (a 1).len (a 2).len)
abbrev acc (a : Args) := allowed [.read,.edit,.read,.scalar] a

theorem header (a : Args) (h : Heap) (x : (a 0).valid) (y : (a 1).valid) (z : (a 2).valid) :
    ∃ s : K.State, s.args = a ∧ s.h = h ∧ s.x 6 = (a 3).value ∧
      Direct.portable ⟨a,fun i => (a i).value,h⟩ =
        K.follow finish (K.iterations action 8 (limit a) 0 s) := by
  have zero : (word 0).toNat = 0 := rfl
  have strict (m n : Nat) : min m n = if m < n then m else n := by split <;> omega
  by_cases yz : (a 1).len < (a 2).len
  · have lt : limit a = min (a 0).len (a 1).len := by unfold limit; omega
    by_cases xy : (a 0).len < (a 1).len
    all_goals
      simp [Direct.portable,K.seq,K.follow,K.branch,K.set,K.State.set,put,
        K.var,K.len,K.lt,K.counted,K.lit,less y.1 z.1,less x.1 y.1,yz,xy,
        zero,small x.1,small y.1,lt,strict]
      refine ⟨_,?_,?_,?_,rfl⟩ <;> rfl
  · have lt : limit a = min (a 0).len (a 2).len := by unfold limit; omega
    by_cases xz : (a 0).len < (a 2).len
    all_goals
      simp [Direct.portable,K.seq,K.follow,K.branch,K.set,K.State.set,put,
        K.var,K.len,K.lt,K.counted,K.lit,less y.1 z.1,less x.1 z.1,yz,xz,
        zero,small x.1,small z.1,lt,strict]
      refine ⟨_,?_,?_,?_,rfl⟩ <;> rfl

end Offsets
