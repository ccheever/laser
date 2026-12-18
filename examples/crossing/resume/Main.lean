import Clients
import Arm

-- @ref LLP 0049.017.008#revision — discharge the hook with the actual
-- decoded program on every valid input, including guard rejection.
open Laser.Edit Laser.Edit.Prefix
namespace Resume

def route (a : Input) : Decision :=
  if (a.views 1).len < (a.views 0).len then .stop (a.views 0).len else .enter

def expect (a : Input) : Answer :=
  if (a.views 1).len < (a.views 0).len then ⟨(a.views 0).len,a.heap⟩
  else walk (action op) (a.views 0).len (a.views 0).base (a.views 1).base a.heap

theorem forwarded (a : Input) : Direct.caller.args a = a := by
  have ordered : Direct.caller.order = [0,1] := rfl
  unfold Caller.args
  rw [ordered]
  have h : (fun i => a.views ([0,1][i]?.getD i)) = a.views := by
    funext i
    match i with
    | 0 | 1 | _+2 => rfl
  rw [h]

theorem domain (v : Views) (fit : Fits (v 0) (v 1)) : valid Direct.caller.toProfile v := by
  obtain ⟨size,small,src,dst,apart⟩ := fit
  change valid ⟨2,1⟩ v
  refine ⟨by decide,?_,?_⟩
  · intro i hi
    change i < 2 at hi
    rcases show i = 0 ∨ i = 1 by omega with rfl|rfl <;> constructor <;> omega
  · intro i hi ne
    change i < 2 at hi
    change i ≠ 1 at ne
    have : i = 0 := by omega
    subst i
    exact apart.imp_right Or.inr

theorem connected : Direct.ConnectedTo route expect := by
  let empty : Input := ⟨fun _ => ⟨0,0⟩,fun _ => 0⟩
  have fits : Fits (empty.views 0) (empty.views 1) :=
    ⟨Nat.le_refl _,by decide +revert,by decide +revert,by decide +revert,Or.inl rfl⟩
  refine ⟨⟨by decide +kernel,⟨empty,domain _ fits,rfl⟩,?_⟩,?_⟩
  · intro a ha
    constructor
    · simp [dispatch,Direct.caller,route,K.lt,K.cmp,K.len,K.start,apply_ite some]
    · rw [forwarded]
      intro ok
      have cap : (a.views 0).len ≤ (a.views 1).len := by
        unfold route at ok
        split at ok <;> first | contradiction | omega
      exact ⟨ha,by simp [K.accepts,Direct.trial,K.start,K.le,K.cmp,K.len,cap]⟩
  · intro a ha
    rw [forwarded]
    by_cases short : (a.views 1).len < (a.views 0).len
    · simp [expect,route,short]
    simp only [expect,route,ite_eq_right short]
    have cap := Nat.le_of_not_lt short
    have small := (ha.2.1 0 (by decide)).1
    refine ⟨⟨0,?_⟩,code.ops,decoded,fun q => runEntry a q cap small⟩
    have computed : computes term op := by
      intro s hs
      first | rfl | exact congrArg some (Nat.mod_eq_of_lt hs).symm
    exact runK computed a.views cap _ 0 (Nat.zero_add _) a.heap (fun _ => 0)

theorem provides : Provides (action op) connected.service.invoke := by
  intro a fit
  rw [connected.invoke a (domain _ fit)]
  exact congrArg some (ite_eq_right (Nat.not_lt.mpr fit.size))

theorem contents (a : Input) (fit : Fits (a.views 0) (a.views 1)) :
    Describes (action op) (a.views 0).len (a.views 0).base (a.views 1).base
      a.heap (expect a) := by
  unfold expect
  rw [ite_eq_right (Nat.not_lt.mpr fit.size)]
  apply describes
  unfold Separate
  obtain ⟨_,_,_,_,_⟩ := fit
  omega

theorem bothCuts (fuel : Nat) (s d : View) (k : Nat) (h : Heap)
    (small : d.len < limit) (src : s.base+s.len < 2^62) (dst : d.base+d.len < 2^62)
    (apart : s.len = 0 ∨ d.len = 0 ∨ s.base+s.len ≤ d.base ∨ d.base+d.len ≤ s.base) :
    Direct.client0.apply connected.service fuel (args s d k) h =
      some (.done (count (action op) s d k h)) :=
  allCuts connected.service provides fuel s d k h small src dst apart

theorem application (fuel : Nat) (s d : View) (k : Nat) (h : Heap)
    (small : d.len < limit) (src : s.base+s.len < 2^62) (dst : d.base+d.len < 2^62)
    (apart : s.len = 0 ∨ d.len = 0 ∨ s.base+s.len ≤ d.base ∨ d.base+d.len ≤ s.base) :
    Direct.client1.apply connected.service fuel (args s d k) h =
      some (.done (observe (action op) s d k h)) :=
  last connected.service provides fuel s d k h small src dst apart
#print axioms application
#print axioms contents
#print axioms bothCuts
end Resume
