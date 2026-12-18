-- @ref LLP 0049.017.010.003#moving-machine-control-flow
import MatchOps
namespace ArmBlock.Route
set_option maxRecDepth 4096
set_option maxHeartbeats 1200000

structure Key where
  left : Nat
  right : Nat
  mode : Sync
  deriving DecidableEq

abbrev Relation := Key → Prop

-- The target may already have executed some control steps when the
-- source is between steps. At the next ordinary operation, both have
-- the same data and their flags obey the checked mode.
def Meet (l r : Words) (R : Relation) (i : Nat) (s : State) (j : Nat) (t : State) :=
  ∃ p q x y a b m z, Lead l i s p x ∧ Lead r j t q y ∧ At x y m ∧
    fetch l p = some a ∧ fetch r q = some b ∧ pair m a b = some z ∧
    (a ≠ .ret → R ⟨p+1,q+1,z⟩)

def Follows (l r : Words) (key : Key) (R : Relation) :=
  ∀ s t, At s t key.mode → Meet l r R key.left s key.right t

inductive Decision where
  | refuse
  | split (k : Atom)
  | ready (more : List Key)

-- Each side traverses its own branches. A predicate split constrains
-- both traversals, including when they ask in different orders.
def verdict (mode : Sync) : Stop → Stop → Decision
  | .found p i a, .found q j b =>
    match pair (after mode i j) a b with
    | none => .refuse
    | some z => .ready (if a = .ret then [] else [⟨p+1,q+1,z⟩])
  | .ask k, _ => .split k
  | _, .ask k =>
    match translate mode k with
    | some atom => .split atom
    | none => .refuse
  | _, _ => .refuse

def decideAt (l r : Words) (key : Key) (f : Facts) :=
  verdict key.mode (seek l f (l.length+1) key.left none)
    (seek r (consult f key.mode) (r.length+1) key.right none)

def explore (question : Facts → Decision) : Nat → Facts → Option (List Key)
  | 0, _ => none
  | fuel+1, f =>
    match question f with
    | .refuse => none
    | .ready todo => some todo
    | .split k => do
      let yes ← explore question fuel (assign f k true)
      let no ← explore question fuel (assign f k false)
      return yes ++ no

variable {l r : Words} {s t : State} {key : Key} {f : Facts}
  {more : List Key} {R : Relation}

theorem decided (state : At s t key.mode) (valid : Valid s f)
    (ans : decideAt l r key f = .ready more) (closed : ∀ k ∈ more, R k) :
    Meet l r R key.left s key.right t := by
  unfold decideAt verdict at ans
  split at ans
  · rename_i p i a q j b left right
    split at ans
    · contradiction
    rename_i z paired
    cases ans
    obtain ⟨lp,la⟩ := found valid left
    obtain ⟨rq,rb⟩ := found (consult_ok state valid) right
    exact ⟨p,q,_,_,a,b,_,z,lp,rq,after_ok state i j,la,rb,paired,
      fun live => closed _ (by simp [live])⟩
  · contradiction
  · split at ans <;> contradiction
  · contradiction

theorem explored {fuel} (state : At s t key.mode) (valid : Valid s f)
    (ok : explore (decideAt l r key) fuel f = some more) (closed : ∀ k ∈ more, R k) :
    Meet l r R key.left s key.right t := by
  induction fuel generalizing f more with
  | zero => contradiction
  | succ fuel ih =>
    rw [explore] at ok
    split at ok
    · contradiction
    · cases ok; exact decided state valid (by assumption) closed
    · rename_i k _
      simp only [Option.bind_eq_bind,Option.bind_eq_some_iff,Option.pure_def,Option.some.injEq] at ok
      obtain ⟨yes,hy,no,hn,rfl⟩ := ok
      have v := valid.add k
      cases h : k.eval s
      · rw [h] at v
        exact ih v hn (fun x hx => closed x (List.mem_append_right _ hx))
      · rw [h] at v
        exact ih v hy (fun x hx => closed x (List.mem_append_left _ hx))

-- Check a finite closed relation by saturation from the two entries.
-- Fuel limits the search, never the number of program loop iterations.
def visit (l r : Words) (splits : Nat) : Nat → List Key → List Key → Bool
  | _, _, [] => true
  | 0, _, _::_ => false
  | fuel+1, seen, k::todo =>
    if k ∈ seen then visit l r splits fuel seen todo else
    match explore (decideAt l r k) splits (fun _ => none) with
    | none => false
    | some next => visit l r splits fuel (k::seen) (next ++ todo)

theorem closed {fuel splits seen todo} (ok : visit l r splits fuel seen todo = true) :
    ∃ R : Relation, (∀ k ∈ seen, R k) ∧ (∀ k ∈ todo, R k) ∧
      ∀ k, R k → k ∈ seen ∨ Follows l r k R := by
  induction fuel generalizing seen todo with
  | zero =>
    cases todo
    · exact ⟨(· ∈ seen),fun _ h => h,by simp,fun _ h => .inl h⟩
    · contradiction
  | succ fuel ih =>
    cases todo with
    | nil => exact ⟨(· ∈ seen),fun _ h => h,by simp,fun _ h => .inl h⟩
    | cons k todo =>
      rw [visit] at ok
      split at ok
      · rename_i checked
        obtain ⟨R,old,rest,proof⟩ := ih ok
        refine ⟨R,old,?_,proof⟩
        intro j hj
        rcases List.mem_cons.mp hj with rfl | h
        · exact old _ checked
        · exact rest _ h
      · split at ok
        · contradiction
        rename_i next done
        obtain ⟨R,old,rest,proof⟩ := ih ok
        have here : Follows l r k R :=
          fun _ _ state => explored state (fun _ _ h => by contradiction) done
            (fun _ h => rest _ (List.mem_append_left _ h))
        refine ⟨R,fun _ h => old _ (List.mem_cons_of_mem _ h),?_,?_⟩
        · intro j hj
          rcases List.mem_cons.mp hj with rfl | h
          · exact old _ (by simp)
          · exact rest _ (List.mem_append_right _ h)
        · intro j hj
          rcases proof _ hj with inSeen | follows
          · rcases List.mem_cons.mp inSeen with rfl | h
            · exact .inr here
            · exact .inl h
          · exact .inr follows

def entry : Key := ⟨0,0,.shared⟩
def check (l r : Words) (fuel : Nat := 1024) (splits : Nat := 8) :=
  visit l r splits fuel [] [entry]

def Closed (l r : Words) (R : Relation) := ∀ k, R k → Follows l r k R

theorem checked {fuel splits} (ok : check l r fuel splits = true) :
    ∃ R : Relation, R entry ∧ Closed l r R := by
  obtain ⟨R,_,init,proof⟩ := closed ok
  exact ⟨R,init _ (by simp),fun k hk => (proof _ hk).resolve_left (by simp)⟩

end ArmBlock.Route
