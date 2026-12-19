-- @ref LLP 0049.017.011#replacing-the-reader
import ElmFare
import Alternatives
namespace Difference
open ArmBlock Laser.Portable Elm.Trail
set_option maxRecDepth 16384
set_option maxHeartbeats 5000000

-- Sixteen readable cells, each 0xff. The last cells are initialized
-- even when they are outside the live prefix. Counting one is observable.
def env : Env :=
  ⟨reader.origin, fun q => if 8192 ≤ q ∧ q < 8256 ∧ q%4 = 0 then some 255 else none, 12288⟩
def regs (n : Nat) : State :=
  ⟨fun i => [8192,16,n,12288][i]?.getD 777, fun _ => ⟨1,2,3,4⟩,⟨true,false⟩,none⟩

def returns (ws : Words) (n x : Nat) :=
  ∃ k t, Edit.Runs ws env 0 (regs n) [] k t ∧ fetch ws k = some .ret ∧
    t.r 0 = 0 ∧ t.result = some x

theorem evidence {ws n x}
    (h : Trace.seek ws Wide.exit (Wide.returned ws x) 128 true env 0 (regs n) [] = true) :
    returns ws n x := by
  obtain ⟨pc,t,w,r,last⟩ := Trace.sound h
  simp only [Wide.returned,List.nil_append,decide_eq_true_eq] at last
  obtain ⟨rfl,ret,status,result⟩ := last
  exact ⟨pc,t,r.run,ret,status,result⟩

def disagrees (ws : Words) (n good bad : Nat) :=
  run env.read (3*n+5) (initial (regs n).r reader.source.params 0)
    reader.source.body = .value good ∧ returns reader.words n good ∧
    returns ws n bad ∧ good ≠ bad

theorem small : disagrees short 3 768 1024 :=
  ⟨by decide +kernel,evidence (by decide +kernel),evidence (by decide +kernel),by decide⟩
theorem wide : disagrees long 15 3840 4096 :=
  ⟨by decide +kernel,evidence (by decide +kernel),evidence (by decide +kernel),by decide⟩
theorem mask : disagrees wrongByte 16 4096 3076 :=
  ⟨by decide +kernel,evidence (by decide +kernel),evidence (by decide +kernel),by decide⟩
theorem sum : disagrees omitted 16 4096 4080 :=
  ⟨by decide +kernel,evidence (by decide +kernel),evidence (by decide +kernel),by decide⟩

#print axioms small
#print axioms wide
#print axioms mask
#print axioms sum
end Difference
