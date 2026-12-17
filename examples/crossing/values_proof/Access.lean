-- Move the right-hand load before its length test. In the model
-- K and the machine still agree on status, memory and write order.
namespace AccessTest
open Refute Laser.Values Arm
set_option maxRecDepth 8000
set_option maxHeartbeats 5000000

def early : Problem :=
  { Direct.trial with words := (Direct.trial.words.set 6 0xf9400026).set 7 0xb4000143 }

def buffers (n : Nat) : Args := fun i =>
  if i = 0 then ⟨0,n+1,0⟩ else ⟨8*(n+1),n,0⟩
def data : Heap := ⟨fun _ => 1,[]⟩
def visible (n : Nat) (v : Visible) :=
  both early (buffers n) data (fun _ => 0) = (some v, some v)

theorem same : visible 0 (1,[]) ∧ visible 1 (1,[(16,2),(0,10)]) := by
  unfold visible
  constructor <;> decide +kernel

theorem past (n : Nat) :
    ¬ allowed early.modes (buffers n) false (8*(n+1) + 8*n) := by
  rintro ⟨i,k,_,size,addr⟩
  unfold Arg.addr buffers at *
  split at size <;> simp_all <;> omega

theorem denied (n : Nat) (small : n = 0 ∨ n = 1) (good : Claim early .all) : False := by
  obtain ⟨_,code,h,run⟩ := good
  have valid : inputs early.modes .all (buffers n) := by
    constructor
    · intro i _
      unfold buffers
      split <;> simp [Arg.valid,Arg.addr] <;> omega
    · simp
  have exit := run _ valid data (fun _ => 0) false
  have image : code = (decode early.words).getD [] := by rw [h]; rfl
  rw [image] at exit
  apply past n
  rcases small with rfl | rfl
  · exact exit.1.2
  · exact exit.1.2

theorem noClaim : ¬ Claim early .all := denied 0 (.inl rfl)

end AccessTest
