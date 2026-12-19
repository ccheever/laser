-- @ref LLP 0049.017.010.003#a-ranked-rule-at-loop-headers
import Path
namespace ArmBlock.Path
open Laser.Portable

-- The index can carry ghost state. The next memory, registers and
-- accumulated edits cannot be chosen by the invariant author.
structure Loop (α : Type) where
  headers : List Nat
  exits : List Nat
  pc : α → Nat
  rank : α → Nat
  live : α → Env → State → Prop
  goal : α → Env → Post

namespace Loop
variable {α : Type} (l : Loop α) {ws : Words}

def nextGoal (x : α) (e : Env) (exit : Exit) (t : State) (w : Writes) :=
  match exit with
  | .cut k =>
    if k ∈ l.headers then
      ∃ y, l.pc y = k ∧ l.rank y < l.rank x ∧ l.live y (Edit.replay e w) t ∧
        ∀ last u v, l.goal y (Edit.replay e w) last u v → l.goal x e last u (w++v)
    else l.goal x e exit t w
  | .ret _ => l.goal x e exit t w

-- No assumed execution to a cut. The segment starts by fetching the
-- header and taking its instruction, unless it is already at RET.
def Segment (ws : Words) (cuts : List Nat) (e : Env) (pc : Nat) (s : State) (test : Post) :=
  ∃ fuel, wp (decodeAll ws) cuts test (fuel+1) false e pc s []

def Closed (ws : Words) :=
  ∀ x e s, l.live x e s → l.pc x ∈ l.headers ∧
    ∃ test, Segment ws (l.headers ++ l.exits) e (l.pc x) s test ∧
      ∀ exit t w, test exit t w → Edit.Runs ws e (l.pc x) s w exit.pc t →
        l.nextGoal x e exit t w

theorem run (proof : l.Closed ws) {x e s} (start : l.live x e s) :
    Reaches ws l.exits e (l.pc x) s (l.goal x e) := by
  generalize size : l.rank x = n
  induction n using Nat.strongRecOn generalizing x e s with
  | ind n ih =>
    obtain ⟨_,test,⟨_,path⟩,next⟩ := proof x e s start
    obtain ⟨exit,t,w,ok,r,a⟩ := sound path
    have h := next exit t w a r
    cases exit with
    | ret k => exact ⟨.ret k,t,w,ok,r,h⟩
    | cut k =>
      by_cases back : k ∈ l.headers
      · simp only [nextGoal,back,ite_true] at h
        obtain ⟨y,rfl,lt,live,accept⟩ := h
        obtain ⟨last,u,v,done,tail,post⟩ := ih (l.rank y) (size ▸ lt) live rfl
        exact ⟨last,u,w++v,done,r.thenRun tail,accept last u v post⟩
      · have last : k ∈ l.exits := (List.mem_append.mp ok.1).resolve_left back
        exact ⟨.cut k,t,w,⟨last,ok.2⟩,r,by simpa only [nextGoal,ite_eq_right back] using h⟩

#print axioms run
end Loop
end ArmBlock.Path
