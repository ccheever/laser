-- @ref LLP 0049.002#revision — compute a separating input. No inference
-- from a theorem failing to compile or a checker running out of time.
namespace Refute
open Laser.Values Arm
set_option maxRecDepth 8000
set_option maxHeartbeats 5000000

abbrev Visible := Word × List (Nat × Word)

def project : K.Result → Option Visible
  | .done v h => some (v,h.writes)
  | _ => none

-- Ignore the permission bit only in this necessary condition.
def run (code : List Op) (acc : Access) (out : Nat) :
    Nat → Link → State → Option Visible
  | _, .outside, s => some (s.x out,s.h.writes)
  | n+1, .target pc, s => do
      let op ← code[pc]?
      let (to,t) := step acc pc s op
      run code acc out n to t
  | _, _, _ => none

theorem projects (code acc out want n pc s)
    (good : meets code acc out want n pc s) :
    run code acc out n pc s = project want := by
  induction n generalizing pc s with
  | zero =>
    cases pc <;> simp [meets] at good
    rw [good.2]
    rfl
  | succ n ih =>
    cases pc with
    | unknown => simp [meets] at good
    | outside =>
      rw [(show _ ∧ _ from good).2]
      rfl
    | target i =>
      cases h : code[i]? with
      | none => simp [meets,h] at good
      | some op =>
        simp [run,h]
        apply ih
        simpa [meets,h] using good

def both (p : Problem) (a : Args) (h : Heap) (x : File) :=
  (project (p.source ⟨a,fun i => (a i).value,h⟩), do
    let code ← decode p.words
    run code (allowed p.modes a) p.output (budget p.modes a) (.target 0)
      ⟨p.entry.foldl (load a) x,h,false,.outside,.unknown,True⟩)

def args (n : Nat) : Args := fun i =>
  if i = 0 then ⟨0,1,0⟩ else ⟨8,n,0⟩
def mem (right : Word) : Heap := ⟨fun addr => if addr = 8 then right else 0,[]⟩

theorem separates (p : Problem) (n : Nat) (r : Word) (good : n ≤ 2)
    (expected actual : Visible)
    (observation : both p (args n) (mem r) (fun _ => 0) = (some expected, some actual))
    (different : expected ≠ actual) : ¬ Claim p .all := by
  rintro ⟨_, code, h, all⟩
  have ok : inputs p.modes .all (args n) := by
    constructor
    · intro i _
      unfold args
      split <;> simp [Arg.valid,Arg.addr] <;> omega
    · simp
  have equal := projects _ _ _ _ _ _ _ (all _ ok (mem r) (fun _ => 0) false)
  unfold both at observation
  rw [h] at observation
  simp only [Option.bind_eq_bind,Option.bind_some] at observation
  rw [equal] at observation
  exact different (Option.some.inj ((congrArg Prod.fst observation).symm.trans
    (congrArg Prod.snd observation)))

end Refute
