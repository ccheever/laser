-- @ref LLP 0049.017.010.003#moving-machine-control-flow
import Route
namespace ArmBlock.Route
set_option maxRecDepth 4096
set_option maxHeartbeats 1200000

-- The target can forget flags, but may then read only facts it can
-- reconstruct. A known Z names a value in the current register bank.
inductive Sync where
  | shared
  | hidden
  | zero (r : Nat)
  deriving DecidableEq

structure Bank (s t : State) : Prop where
  r : t.r = s.r
  v : t.v = s.v
  result : t.result = s.result

def Sync.holds (s t : State) : Sync → Prop
  | .shared => t.f = s.f
  | .hidden => True
  | .zero r => t.f.z = (s.low r == 0)

structure At (s t : State) (mode : Sync) : Prop extends Bank s t where
  flags : mode.holds s t

theorem same (s : State) : At s s .shared := ⟨⟨rfl,rfl,rfl⟩,rfl⟩
theorem Bank.eq {s t} (h : Bank s t) : t = s.flags t.f := by
  cases s; cases t; cases h; simp_all [State.flags]
theorem At.eq {s t} (h : At s t .shared) : t = s := by
  rw [h.toBank.eq,show t.f = s.f from h.flags]; rfl

theorem mark_eq {s t} (h : Bank s t) (a b) : mark t (some (a,b)) = mark s (some (a,b)) := by
  rw [h.eq]
  cases b <;> rfl

-- Canonicalize only a fact that can be read. In particular a fresh
-- write invalidates the prior register version even at the same PC.
def translate (mode : Sync) (k : Atom) : Option Atom :=
  match k with
  | .flag none c =>
    match mode, c with
    | .shared, _ => some k
    | .zero d, .eq => some (.zero d)
    | _, _ => none
  | _ => some k

def consult (f : Facts) (mode : Sync) : Facts := fun k => (translate mode k).bind f

theorem translate_ok {s t m k j} (state : At s t m) (map : translate m k = some j) :
    k.eval t = j.eval s := by
  cases k with
  | zero r =>
    cases map
    simp [Atom.eval,State.low,state.r]
  | flag expr c =>
    cases expr with
    | some x =>
      cases map
      rcases x with ⟨a,b⟩
      simp only [Atom.eval,mark_eq state.toBank]
    | none =>
      cases m with
      | shared => cases map; rw [state.eq]
      | hidden => contradiction
      | zero d => cases c <;> try contradiction
                  cases map; exact state.flags

theorem consult_ok {s t m f} (state : At s t m) (valid : Valid s f) :
    Valid t (consult f m) := by
  intro k v h
  obtain ⟨j,hj,hv⟩ := Option.bind_eq_some_iff.mp h
  exact (translate_ok state hj).trans (valid _ _ hv)

def after (mode : Sync) (l r : Mark) : Sync :=
  if (l = r ∧ (mode = .shared ∨ l ≠ none)) then .shared else .hidden

theorem after_ok {s t m} (state : At s t m) (l r : Mark) :
    At (mark s l) (mark t r) (after m l r) := by
  unfold after
  split
  · rename_i h
    obtain ⟨rfl,h⟩ := h
    cases l with
    | none =>
      have eq := h.resolve_right (by simp)
      subst m; rw [state.eq]; exact same _
    | some x =>
      rcases x with ⟨a,b⟩
      rw [mark_eq state.toBank]
      exact same _
  · refine ⟨?_,trivial⟩
    cases l <;> cases r <;> simp [mark,State.flags] <;>
      exact ⟨state.r,state.v,state.result⟩

end ArmBlock.Route
