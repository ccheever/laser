-- @ref LLP 0049.019.004#carry-a-nested-edit-to-paired-stores
import Names
namespace Laser.Portable

-- A path within the checked definition. "after" is the entire
-- continuation, including enclosing iterations, not just their bodies.
structure Scope where
  fn : Definition
  body : List Stmt
  after : List Stmt

def Definition.root (d : Definition) : Scope := ⟨d,d.body,[]⟩

def Scope.focus (s : Scope) (key : Anchor) :=
  {s.fn with body := s.body}.loop? key

def Scope.atLoop (s : Scope) (key : Anchor)
    (ok : (s.focus key).isSome := by rfl) :=
  (s.focus key).get ok ++ s.after

-- The proposed progress parameters still have to follow from walk.
-- In particular an edit to the original bound cannot reset the stop.
def Scope.inside? (s : Scope) (key : Anchor) (k stop : Nat) : Option Scope :=
  match s.focus key with
  | some (.counted iv _ _ inv body :: more) =>
    some ⟨s.fn,body,.progress iv (k+1) stop inv body :: (more ++ s.after)⟩
  | some (.loop cond inv body :: more) =>
    some ⟨s.fn,body,.again cond inv body :: (more ++ s.after)⟩
  | _ => none

def Scope.inside (s : Scope) (key : Anchor) (k stop : Nat)
    (ok : (s.inside? key k stop).isSome := by rfl) :=
  (s.inside? key k stop).get ok

def arms (id : Nat) (taken : Bool) : List Stmt → List (List Stmt × List Stmt)
  | [] => []
  | .branch cond yes no :: more =>
    let tail := arms id taken more
    if cond.uses id then ((if taken then yes else no),more) :: tail else tail
  | _ :: more => arms id taken more

def Scope.arm? (s : Scope) (name : String) (taken : Bool) : Option Scope := do
  let (body,more) ← unique? (arms (← s.fn.lookup name) taken s.body)
  return ⟨s.fn,body,more ++ s.after⟩

def Scope.arm (s : Scope) (name : String) (taken : Bool)
    (ok : (s.arm? name taken).isSome := by rfl) :=
  (s.arm? name taken).get ok

theorem walk_append {m s c a w t d b x u e}
    (h : walk m a s c = some (w,t,d))
    (j : walk (applyWrites m w) b t d = some (x,u,e)) :
    walk m (a+b) s c = some (w++x,u,e) := by
  induction a generalizing m s c w with
  | zero =>
    simp [walk] at h
    obtain ⟨rfl,rfl,rfl⟩ := h
    rw [Nat.zero_add]
    exact j
  | succ a ih =>
    rw [walk] at h
    rw [Nat.succ_add,walk]
    cases f : tick m s c with
    | none => rw [f] at h; contradiction
    | some step =>
      rw [f] at h
      cases step with
      | done => contradiction
      | next v g => exact ih h j
      | write p y g =>
        simp only [Option.map_eq_some_iff] at h
        obtain ⟨⟨q,v,r⟩,l,pair⟩ := h
        simp only [Prod.mk.injEq] at pair
        obtain ⟨rfl,rfl,rfl⟩ := pair
        change (walk (update m p y) (a+b) s g).map _ = _
        rw [ih l j]
        rfl

def cells (p x : Nat) : Nat → Writes
  | 0 => []
  | n+1 => (p,x) :: cells (p+4) x n

theorem cells_join (p x a b : Nat) :
    cells p x a ++ cells (p+4*a) x b = cells p x (a+b) := by
  induction a generalizing p with
  | zero => simp [cells]
  | succ a ih =>
    rw [Nat.succ_add,cells,cells,List.cons_append,
      show p+4*(a+1) = p+4+4*a by omega,ih]

-- A reusable counted sequence of transfers. Every step has the same
-- footprint width but may choose different successors for unrelated locals.
theorem tiles (code : Nat → List Stmt) (live : Nat → Locals → Prop)
    (base x width cost stop : Nat)
    (step : ∀ j m s, j < stop → live j s → ∃ t,
      walk m cost s (code j) = some (cells (base+4*(j*width)) x width,t,code (j+1)) ∧
      live (j+1) t)
    (j n m s) (h : j+n ≤ stop) (a : live j s) :
    ∃ t, walk m (n*cost) s (code j) =
      some (cells (base+4*(j*width)) x (n*width),t,code (j+n)) ∧ live (j+n) t := by
  induction n generalizing j m s with
  | zero => exact ⟨s,by simp [cells,walk],a⟩
  | succ n ih =>
    obtain ⟨t,p,v⟩ := step j m s (by omega) a
    obtain ⟨u,q,r⟩ := ih (j+1) (applyWrites m (cells (base+4*(j*width)) x width)) t (by omega) v
    have join := walk_append p q
    rw [Nat.add_mul j 1 width,Nat.one_mul,Nat.mul_add 4,← Nat.add_assoc,
      cells_join,show j+1+n = j+(n+1) by omega] at join
    rw [Nat.succ_mul n cost,Nat.succ_mul n width,Nat.add_comm (n*cost),Nat.add_comm (n*width)]
    exact ⟨u,join,by rwa [show j+(n+1) = j+1+n by omega]⟩

end Laser.Portable
