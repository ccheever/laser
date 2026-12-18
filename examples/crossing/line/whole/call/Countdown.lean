-- @ref LLP 0050.001.008#second-review
import StepsToReturn
import Cascade
open ArmBlock ArmBlock.Link Laser.Portable Cascade
namespace Countdown
set_option maxRecDepth 8192
set_option maxHeartbeats 1800000

def steps (d : Nat) := 4*d+5
def body := Path.decodeAll peer1.words

theorem cost (s : State) (p d : Nat) (slot : s.r 2 = p) (free : s.result = none)
    (room : p+4 ≤ 18446744073709551616) (distance : W (s.r 0) - W (s.r 1) = d) :
    ∃ v, count body (outputOnly peer1 p) (steps d) 0 s = some (0,v) ∧
      v.r 0 = 0 ∧ v.result = some (min (W (s.r 0)) (W (s.r 1))) := by
  have ls (a b : Nat) : (compare32 a b).test .ls = decide (a ≤ b) := by
    apply Bool.eq_iff_iff.mpr
    simp [Flags.test,compare32]
    omega
  have address : X p = p := Nat.mod_eq_of_lt (by omega)
  induction d generalizing s with
  | zero =>
    have done : W (s.r 0) ≤ W (s.r 1) := by omega
    conv in body => cbv
    simp [steps,count,next,exec,Addr.get,State.low,State.set,State.flags,Operand.get,
      Option.join,guard,slot,free,outputOnly,ls,done,address,Nat.min_eq_left done]
  | succ d ih =>
    let t := (s.flags (compare32 (W (s.r 0)) (W (s.r 1)))).set 0 (W (s.r 0)-1)
    have more : ¬ W (s.r 0) ≤ W (s.r 1) := by omega
    have one : W (s.r 0 + 18446744073709551616 - X 1) = W (s.r 0)-1 := by
      unfold W X at *
      omega
    have rest : W (t.r 0) = W (s.r 0)-1 := by
      change W (W (s.r 0)-1) = _
      unfold W
      omega
    obtain ⟨v,run,zero,value⟩ := ih t slot free (by rw [rest]; change W (s.r 0)-1-W (s.r 1)=d; omega)
    refine ⟨v,?_,zero,?_⟩
    · rw [show steps (d+1) = steps d+4 from by unfold steps; omega]
      conv in body => cbv
      simp [count,next,exec,State.low,State.set,State.flags,Operand.get,clip,Option.join,ls,more,one]
      exact run
    · rw [value,rest]
      change some (min _ (W (s.r 1))) = _
      rw [Nat.min_eq_right (by omega),Nat.min_eq_right (by omega)]

theorem computes : Computes peer1 := by
  intro cells b p live _ room slot free
  obtain ⟨v,run,status,value⟩ := cost b.regs p _ slot free room rfl
  unfold body at run
  obtain ⟨_,path,done⟩ := counted run
  exact ⟨v,Leaf.narrow rfl ⟨free,fun _ _ h => by contradiction⟩ live path done value,
    status,Frame.preserved (by decide +kernel) path⟩

def oneMore : State := ⟨fun i => if i = 2 then 512 else if i = 0 then 6 else 5,
  fun _ => ⟨0,0,0,0⟩,⟨false,false⟩,none⟩

theorem refused : ¬ FitsBudget peer1 2 5 := by
  intro h
  have short : count body (outputOnly peer1 512) 5 0 oneMore = none := by decide +kernel
  have ok := h oneMore 512 rfl rfl (by decide) (by decide)
  rw [show Path.decodeAll peer1.words = body from rfl,short] at ok
  contradiction

#print axioms computes
#print axioms refused
end Countdown
