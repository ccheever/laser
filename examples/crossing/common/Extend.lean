-- @ref LLP 0049.017.014#chunk-contracts
import Route

namespace Route
variable {σ α β δ : Type}

-- A successful observation in the smaller model has a related
-- observation in the larger one. Rejection in the smaller model
-- imposes no obligation in the larger one.
def Preserves (r : α → β → Prop) (x : Option α) (y : Option β) :=
  ∀ u, x = some u → ∃ v, y = some v ∧ r u v

theorem empty {r : α → β → Prop} {y : Option β} : Preserves r none y := by
  intro _ h;cases h

def More (x y : Option δ) := ∀ {u}, x = some u → y = some u

structure Extension (p : Policy σ α) (q : Policy σ β) (r : α → β → Prop) : Prop where
  fetch : ∀ pc w, More (p.fetch pc w) (q.fetch pc w)
  exits : q.exits = p.exits
  stop : q.canStop = p.canStop
  atExit : ∀ pc s l, p.exits.contains pc = true →
    Preserves r (p.obs s l (.exit pc)) (q.obs s l (.exit pc))
  atRead : ∀ pc addr s l, Preserves r (p.obs s l (.read pc addr)) (q.obs s l (.read pc addr))
  done : ∀ s l link, Preserves r (p.done s l link) (q.done s l link)
  step : ∀ w s l, More (p.step w s l) (q.step w s l)
  call : ∀ d ret s l, More (p.call d ret s l) (q.call d ret s l)
  byte : ∀ a l, More (p.load8 a l) (q.load8 a l)
  read : ∀ a l, More (p.load a l) (q.load a l)
  wide : ∀ a l, More (p.load64 a l) (q.load64 a l)
  write : ∀ a v l, More (p.store a v l) (q.store a v l)
  save : ∀ a v l, More (p.store64 a v l) (q.store64 a v l)

set_option maxHeartbeats 1800000 in
theorem Extension.run {p : Policy σ α} {q : Policy σ β} {r : α → β → Prop}
    (h : Extension p q r) (c : Code) (n : Nat) (pc : Int) (s : State) (l : σ) :
    Preserves r (execute c p n pc s l) (execute c q n pc s l) := by
  induction n generalizing pc s l with
  | zero => exact empty
  | succ n ih =>
    rw [execute,execute,h.exits,h.stop]
    split
    · exact empty
    split
    · next stop => exact h.atExit _ _ _ (Bool.and_eq_true_iff.mp stop).1
    cases raw : c.lookup pc.toNat with
    | none => exact empty
    | some w =>
      rw [show (some w).bind (p.fetch pc.toNat) = p.fetch pc.toNat w from rfl,
        show (some w).bind (q.fetch pc.toNat) = q.fetch pc.toNat w from rfl]
      cases old : p.fetch pc.toNat w with
      | none => exact empty
      | some op =>
        rw [h.fetch _ _ old]
        cases op <;> try dsimp only [byZero]
        all_goals try exact h.atRead _ _ _ _
        all_goals try exact h.done _ _ _
        all_goals try exact ih _ _ _
        case' storePair wide => cases wide
        all_goals try simp only [bind,Option.bind,Bool.false_eq_true,ite_false,ite_true]
        all_goals
          repeat' first
            | exact empty
            | exact ih _ _ _
            | split <;> rename_i eq <;> try first
              | simp only [h.step _ _ _ eq]
              | simp only [h.call _ _ _ _ eq]
              | simp only [h.byte _ _ eq]
              | simp only [h.read _ _ eq]
              | simp only [h.wide _ _ eq]
              | simp only [h.write _ _ _ eq]
              | simp only [h.save _ _ _ eq]

end Route
