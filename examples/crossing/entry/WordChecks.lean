-- @ref LLP 0049.019.005#endpoints-and-a-concrete-execution
-- @ref LLP 0049.019.005#first-eligible-visit
import Live
import Wide
namespace ArmBlock.WordChecks
open Laser.Portable
set_option maxHeartbeats 1200000

def env : Env := ⟨0,fun _ => some 99,512⟩
def state (base : Nat) : State :=
  ⟨fun i => if i = 0 then base else if i = 3 then 4294967337 else 8589934634,
    fun i => if i = 1 then ⟨1,2,3,4⟩ else ⟨5,6,7,8⟩,⟨false,true⟩,none⟩

-- One editable object. STP q1,q2,[x0], STP w3,w4,[x0,#12],
-- LDP q5,q6,[x0], LDP w7,w8,[x0,#12]. A four-byte shift places
-- the W pair across two different vectors. Dirty upper halves
-- cannot enter the log or the two subsequent reads.
def mixed : Words := [0xad000801,0x29019003,0xad401805,0x2941a007,0xd65f03c0]
def log : Writes :=
  [(1028,1),(1032,2),(1036,3),(1040,4),(1044,5),(1048,6),(1052,7),(1056,8),
   (1040,41),(1044,42)]
def seen (s : State) := (s.v 5).c = 3 ∧ (s.v 5).d = 41 ∧ (s.v 6).a = 42 ∧
    (s.v 6).b = 6 ∧ s.r 7 = 41 ∧ s.r 8 = 42

theorem crossing : ∃ t, Edit.Runs mixed env 0 (state 1028) log 4 t ∧ seen t := by
  let post : Trace.Test := fun _ k s w =>
    decide (k = 4 ∧ w = log ∧ (s.v 5).c = 3 ∧ (s.v 5).d = 41 ∧ (s.v 6).a = 42 ∧
      (s.v 6).b = 6 ∧ s.r 7 = 41 ∧ s.r 8 = 42)
  have checked : Trace.seek mixed Wide.exit post mixed.length true env 0 (state 1028) [] = true := by
    unfold post; decide +kernel
  obtain ⟨k,t,w,steps,ok⟩ := Trace.sound checked
  simp only [post,decide_eq_true_eq,List.nil_append] at ok
  obtain ⟨rfl,rfl,values⟩ := ok
  exact ⟨t,steps.run,values⟩

-- Move the vector load ahead of the W pair. The log and final
-- memory still match, but the observed lanes must now be 4 and 5.
example : Trace.seek [0xad000801,0xad401805,0x29019003,0x2941a007,0xd65f03c0] Wide.exit
    (fun _ _ s w => decide (w = log ∧ (s.v 5).d = 4 ∧ (s.v 6).a = 5))
    5 true env 0 (state 1028) [] = true := by decide +kernel

example : exec env 0 (state 1028) (.lowLane 7 1) = some ((state 1028).set 7 1) := by rfl
example : exec env 0 ((state 1028).vec 1 ⟨4294967297,0,0,0⟩) (.lowLane 7 1) =
    some (((state 1028).vec 1 ⟨4294967297,0,0,0⟩).set 7 1) := by rfl

def possible (word : Nat) (s : State) :=
  Trace.visit [word,0xd65f03c0] 1 (fun _ _ _ _ => true) env 0 s []

def accept : Trace.Test := fun _ _ _ _ => true

-- Failure is final at the first eligible match. Repeating a visit
-- requires a step even when the register file and memory are unchanged.
def revisits : Words := [0xd503201f,0x91000400,0x17ffffff]
def incremented : Trace.Test := fun _ _ s _ => s.r 0 == 1029
example :
    Trace.visit revisits 1 incremented env 0 (state 1028) [] = false ∧
    Trace.visit revisits 1 (Trace.visit revisits 1 incremented) env 0 (state 1028) [] = true ∧
    Trace.visit [0xd503201f,0xd65f03c0] 0 accept env 0 (state 1028) [] = false ∧
    Trace.visit [0x14000000] 0 accept env 0 (state 1028) [] = true := by decide +kernel

-- Exact fuel, one fetch short, and a nonexistent or undecodable destination.
example : Trace.seek mixed Wide.exit accept 5 true env 0 (state 1028) [] = true ∧
    Trace.seek mixed Wide.exit accept 4 true env 0 (state 1028) [] = false ∧
    Trace.visit [0xd503201f] 1 accept env 0 (state 1028) [] = false ∧
    Trace.visit [0xd503201f,0xffffffff] 1 accept env 0 (state 1028) [] = false ∧
    Trace.visit [0xd65f03c0,0xd503201f] 1 accept env 0 (state 1028) [] = false := by decide +kernel

-- Rewriting the same two words preserves final memory. It still
-- cannot satisfy the single-store obligation.
def once : Trace.Test := fun _ _ _ w => decide (w = [(1028,41),(1032,42)])
example : Trace.visit [0x29001003,0xd65f03c0] 1 once env 0 (state 1028) [] = true ∧
    Trace.visit [0x29001003,0x29001003,0xd65f03c0] 2 once env 0 (state 1028) [] = false :=
  by decide +kernel

example : location? [] "entry" = none ∧
    location? [(spelling "e",0),(spelling "alias",0)] "e" = some 0 ∧
    location? [(spelling "e",0),(spelling "e",0)] "e" = none ∧
    location? [(spelling "e",Laser.Dispatch.words.length)] "e" = none := by decide +kernel

-- STP w3,w4,[x0]. The second word also has to fit.
example : possible 0x29001003 (state (2^64-8)) = true ∧
    possible 0x29001003 (state (2^64-4)) = false ∧
    possible 0x29001003 (state 1026) = false := by decide +kernel
example : ¬ Edit.SlotFor 8 env [(516,99)] :=
  fun h => (by decide : ¬(516+4 ≤ 512 ∨ 512+8 ≤ 516)) (h.2.2 516 99 (by simp))
example : ¬ Edit.SlotFor 8 env [(512,99)] :=
  fun h => (by decide : ¬(512+4 ≤ 512 ∨ 512+8 ≤ 512)) (h.2.2 512 99 (by simp))
example : ¬ Edit.SlotFor 8 {env with output := 516} [] :=
  fun h => (by decide : ¬(516%8 = 0)) h.1
def done := {(state 1028) with result := some 3}
example : [0x29001003,0xad000801,0xb8004403,0xb8404409,0x2941a007,0xad401805].all
    (fun word => !(possible word done)) = true := by decide +kernel
-- Post-indexed destination/base alias is outside the admitted forms.
example : decode 0 0xb8404400 = none ∧ decode 0 0xb8004400 = none := by decide +kernel

-- No register writes. A conditional edge that can leave and come back
-- still fails. Also refuse a jump of unknown destination and a bad word.
def any : Frame := ⟨fun _ => true,fun _ => true,true⟩
example : Live.check [0xd503201f,0x54ffffe0] (Live.interval 0 1) any = false ∧
    Live.check [0xd61f0000] (Live.interval 0 1) any = false ∧
    Live.check [0xd503201f,0xffffffff] (Live.interval 0 1) any = false := by decide +kernel
example : Live.check [0xb8004403] (Live.interval 0 1)
    {any with scalar := fun j => j != 0} = false := by decide +kernel

#print axioms crossing
end ArmBlock.WordChecks
