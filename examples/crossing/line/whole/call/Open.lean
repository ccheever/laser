-- @ref LLP 0049.019.007#revised-experiment
import Replay
import Lines
namespace Line.Edit.Joint
open ArmBlock Laser.Portable Visit
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000

def live : Inputs.Mask :=
  ⟨fun i => i == 0 || i == 2 || i == 6,fun i => i == 1 || i == 3 || i == 4 || i == 5,
    fun _ => false,false⟩

def accepted : Case → Nat
  | .exact | .large => 48 | .retry => 47 | .invalid => 0

def value : Case → Nat
  | .exact => Visit.pack 48 1176
  | .large => Visit.pack 48 0xa206d128
  | .retry => Visit.pack 49 1135
  | .invalid => 18446744073709551615

def logFor (c : Case) := (data c).records (accepted c)
def readyFor (c : Case) (s : State) :=
  Start (batch c) s.r ∧ s.r 6 = 10000 ∧ s.result = none

theorem simulated (c : Case) : Inputs.check writer.words live (value c) 8 (logFor c)
    (start (input c) 10000) (data c).args = true := by
  cases c <;> decide +kernel

theorem free {c : Case} {s : State} (h : readyFor c s) :
    Connected (batch c) 10000 s (logFor c) (value c) := by
  have a := args c
  have same : Inputs.Same live (data c).args s := by
    refine ⟨?_,?_,fun _ b => by contradiction,fun b => by contradiction,h.2.2⟩
    · intro j b
      simp only [live,Bool.or_eq_true,beq_iff_eq] at b
      rcases b with (rfl|rfl)|rfl
      · exact h.1.src.trans a.src.symm
      · exact h.1.line.trans a.line.symm
      · exact h.2.1
    · intro j b
      simp only [live,Bool.or_eq_true,beq_iff_eq] at b
      rcases b with ((rfl|rfl)|rfl)|rfl
      · exact h.1.len.trans a.len.symm
      · exact h.1.cap.trans a.cap.symm
      · exact h.1.used.trans a.used.symm
      · exact h.1.limit.trans a.limit.symm
  refine join ⟨placed c,h.1,h.2.2,h.2.1,pre c,?_,?_,Inputs.execute same (simulated c)⟩
  · cases c <;> decide +kernel
  · have init : initial s.r producer.params 0 = initial (data c).args.r producer.params 0 := by
      simp only [signature.1,initial,h.1.src,h.1.line,h.1.len,h.1.cap,h.1.used,h.1.limit,
        a.src,a.line,a.len,a.cap,a.used,a.limit]
    unfold execute
    rw [init]
    cases c <;> decide +kernel

#print axioms free
end Line.Edit.Joint
