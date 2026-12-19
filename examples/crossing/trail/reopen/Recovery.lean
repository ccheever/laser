-- @ref LLP 0049.017.011#restoring-room-after-a-pop
import Boundaries

namespace Recovery
open ArmBlock Laser.Portable
set_option maxRecDepth 16384
set_option maxHeartbeats 16000000

-- Full buffer [11,22,33,44]. Two removals expose room for both
-- remaining inputs. Check the first visit to either pair or done.
def env (origin : Nat) : Env :=
  ⟨origin, fun p => match p with
    | 4096 | 8204 => some 44
    | 4100 | 8200 => some 33
    | 4104 => some 55
    | 4108 => some 66
    | 8192 => some 11
    | 8196 => some 22
    | _ => none, 12288⟩

def regs : State :=
  ⟨fun i => [4096,4,8192,4,4,12288][i]?.getD 777, fun _ => ⟨1,2,3,4⟩,⟨true,false⟩,none⟩

def edits : Writes := [(8200,55),(8204,66)]
def visit (pair done : Nat) : Trace.Cut := fun i _ => i == pair || i == done

def reached (ws : Words) (e : Env) (pair done pc n : Nat) (w : Writes) :=
  ∃ s, Trace.First ws (visit pair done) true e 0 regs w pc s ∧ s.r 6 = n ∧ s.r 4 = n

theorem witness {ws e pair done pc n w}
    (hit : Trace.seek ws (visit pair done)
      (fun _ j s v => decide (j = pc ∧ s.r 6 = n ∧ s.r 4 = n ∧ v = w)) 120 true e 0 regs [] = true) :
    reached ws e pair done pc n w := by
  obtain ⟨_,s,_,first,h⟩ := Trace.sound hit
  simp only [decide_eq_true_eq,List.nil_append] at h
  obtain ⟨rfl,a,b,rfl⟩ := h
  exact ⟨s,first,a,b⟩

-- Losing the consumed count on refresh or skipping the update on
-- a scalar removal gives the right complete history here, but
-- never takes the pair.
def recovers (a : LinkedEntry) (wrong : Words)
    (p : (a.location? "pair").isSome) (d : (a.location? "done").isSome) :=
  let pair := (a.location? "pair").get p
  let done := (a.location? "done").get d
  let e := env a.origin
  let same (ws : Words) :=
    Wide.checkWith (fun _ => true) ws (Trail.pack 4 4) edits e 0 regs [] = true
  same a.words ∧ same wrong ∧
    reached a.words e pair done pair 2 [] ∧ reached wrong e pair done done 4 edits

theorem feed : recovers Elm.Trail.writer Difference.stuck (by decide +kernel) (by decide +kernel) :=
  ⟨by decide +kernel,by decide +kernel,witness (by decide +kernel),witness (by decide +kernel)⟩

theorem refill : recovers Fir.Trail.writer Difference.stuckAgain (by decide +kernel) (by decide +kernel) :=
  ⟨by decide +kernel,by decide +kernel,witness (by decide +kernel),witness (by decide +kernel)⟩

#print axioms feed
#print axioms refill
end Recovery
