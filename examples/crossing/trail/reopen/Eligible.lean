-- @ref LLP 0049.017.011#restoring-room-after-a-pop
import Boundaries

namespace Eligible
open ArmBlock Laser.Portable
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

def load := Op.act (.loadWW 7 8 12 (.plus 0))

def stop (scalar : Nat) : Trace.Cut :=
  fun k op => decide (k = scalar ∨ op = load)

def wants (scalar : Nat) (eligible : Bool) : Trace.Test :=
  fun _ k _ w => decide (w = []) && (decide (k ≠ scalar) == eligible)

-- The Boolean replay has to reach the first branch destination.
-- In the positive case inspect the actual decoded paired load.
theorem first {ws : Words} {scalar e pc s eligible}
    (ok : Trace.seek ws (stop scalar) (wants scalar eligible) 5 true e pc s [] = true) :
    ∃ j t, Trace.First ws (stop scalar) true e pc s [] j t ∧
      if eligible then j ≠ scalar ∧ fetch ws j = some load else j = scalar := by
  obtain ⟨j,t,w,seen,post⟩ := Trace.sound ok
  obtain ⟨op,f,hit⟩ := seen.arrived
  simp only [stop,decide_eq_true_eq] at hit
  simp only [wants,List.nil_append,Bool.and_eq_true,decide_eq_true_eq,beq_iff_eq] at post
  obtain ⟨rfl,which⟩ := post
  refine ⟨j,t,seen,?_⟩
  cases eligible
  · simpa using which
  · have ne := of_decide_eq_true which
    exact ⟨ne,(hit.resolve_left ne) ▸ f⟩

-- The input count, capacity and cached limit come from the writer
-- invariant. Check the actual instructions up to the first load or
-- scalar fallback. Do not infer the choice from the result packet.
def dispatch (a : LinkedEntry)
    (b : (a.location? "batch").isSome) (d : (a.location? "scalar").isSome) :=
  let pc := (a.location? "batch").get b
  let scalar := (a.location? "scalar").get d
  ∀ (e : Env) (s : State) (v : ElmLoop.Trail.Feed.Views) (i n : Nat),
    v.len ≤ 1048576 → s.r 6 = i → ElmLoop.Trail.Feed.window v i n (s.r 11) →
    Trace.seek a.words (stop scalar) (wants scalar (decide (i+2 ≤ v.len ∧ n+2 ≤ v.cap)))
      5 true e pc s [] = true

macro "check_dispatch" : tactic => `(tactic| (
  unfold dispatch
  dsimp only
  intro e s v i n small idx win
  have low := win.1
  have high := win.2.1
  have exactEnd := ElmLoop.Trail.Feed.fastPath win
  have twice : W (i+2) = i+2 := Nat.mod_eq_of_lt (by omega)
  have width : W (s.r 11) = s.r 11 := Nat.mod_eq_of_lt (by omega)
  conv in stop _ => arg 1; cbv
  conv in wants _ _ => arg 1; cbv
  conv in Trace.seek _ _ _ _ _ _ _ _ _ => arg 7; cbv
  iterate 3
    rw [Trace.seek]
    conv in fetch _ _ => cbv
    simp [stop,load]
    rw [Trace.step_iff]
    simp [Path.step,Path.change,Path.ordinary,ArmBlock.next,exec]
  simp [State.flags,State.set,Operand.get,clip,State.low,idx,twice,width]
  split
  · rw [Trace.seek]
    conv in fetch _ _ => cbv
    simp [stop,wants] <;> omega
  · rw [Trace.seek]
    conv in fetch _ _ => cbv
    simp [stop,load]
    rw [Trace.step_iff]
    simp [Path.step,Path.change,Path.ordinary,ArmBlock.next,exec]
    rw [Trace.seek]
    conv in fetch _ _ => cbv
    simp [stop,load,wants] <;> omega
  ))

theorem feed : dispatch Elm.Trail.writer (by decide +kernel) (by decide +kernel) := by check_dispatch
theorem refill : dispatch Fir.Trail.writer (by decide +kernel) (by decide +kernel) := by check_dispatch
#print axioms first
#print axioms feed
#print axioms refill
end Eligible
