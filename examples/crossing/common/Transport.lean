-- @ref LLP 0049.017.014#replaying-effects
import Route

namespace Route

-- Change the representation of the policy state and its result.
-- State and answer types may differ, including their observations.
def liftRight {δ σ τ : Type} (f : σ → τ) (p : δ × σ) : δ × τ := (p.1,f p.2)

structure Transport {σ τ α β : Type} (p : Policy σ α) (q : Policy τ β)
    (f : σ → τ) (g : α → β) : Prop where
  fetch : q.fetch = p.fetch
  exits : q.exits = p.exits
  stop : ∀ l, q.canStop (f l) = p.canStop l
  observe : ∀ s l a, q.obs s (f l) a = (p.obs s l a).map g
  finish : ∀ s l a, q.done s (f l) a = (p.done s l a).map g
  calls : ∀ target link s l, q.call target link s (f l) =
    (p.call target link s l).map (liftRight f)
  read8 : ∀ a l, q.load8 a (f l) = (p.load8 a l).map (liftRight f)
  read : ∀ a l, q.load a (f l) = (p.load a l).map (liftRight f)
  readWide : ∀ a l, q.load64 a (f l) = (p.load64 a l).map (liftRight f)
  write : ∀ a v l, q.store a v (f l) = (p.store a v l).map f
  writeWide : ∀ a v l, q.store64 a v (f l) = (p.store64 a v l).map f
  steps : ∀ w s l, q.step w s (f l) = (p.step w s l).map (liftRight f)

-- A proof about the hooks suffices for arbitrary instruction graphs,
-- including multiple calls, pairs, loops, rejection and fuel exhaustion.
set_option maxHeartbeats 1500000 in
theorem Transport.run {σ τ α β : Type} {p : Policy σ α} {q : Policy τ β}
    {f : σ → τ} {g : α → β} (h : Transport p q f g)
    (code : Code) (fuel : Nat) (pc : Int) (s : State) (l : σ) :
    execute code q fuel pc s (f l) = (execute code p fuel pc s l).map g := by
  induction fuel generalizing pc s l with
  | zero => rfl
  | succ n ih =>
    rw [execute,execute,h.exits,h.stop,h.fetch]
    split
    · rfl
    split
    · exact h.observe _ _ _
    generalize (code.lookup pc.toNat).bind (p.fetch pc.toNat) = found
    cases found with
    | none => rfl
    | some op =>
      cases op <;> try dsimp only [byZero]
      all_goals try exact ih _ _ _
      all_goals try exact h.observe _ _ _
      all_goals try exact h.finish _ _ _
      all_goals try
        (repeat' first | rfl | exact ih _ _ _ | split)
        done
      case plugin w =>
        rw [h.steps]
        cases p.step w s l with
        | none => rfl
        | some out => cases out;exact ih _ _ _
      case call dest =>
        rw [h.calls]
        cases p.call dest (BitVec.ofNat 64 (pc+4).toNat) s l with
        | none => rfl
        | some out => cases out;exact ih _ _ _
      case loadByte d a i =>
        rw [h.read8]
        cases p.load8 (s.r a + s.r i) l with
        | none => rfl
        | some out => cases out;exact ih _ _ _
      case load32 d a i =>
        rw [h.read]
        cases p.load (s.r a + low (s.r i)*4) l with
        | none => rfl
        | some out => cases out;exact ih _ _ _
      case loadX32 d a i =>
        rw [h.read]
        cases p.load (s.r a + s.r i*4) l with
        | none => rfl
        | some out => cases out;exact ih _ _ _
      case loadOffset d a k post =>
        rw [h.read]
        cases p.load (s.r a + BitVec.ofNat 64 k) l with
        | none => rfl
        | some out => cases out;exact ih _ _ _
      case store32 d a i =>
        rw [h.write]
        cases p.store (s.r a + low (s.r i)*4) (low (s.r d)) l
        · rfl
        · exact ih _ _ _
      case storeOffset d a k =>
        rw [h.write]
        cases p.store (s.r a + BitVec.ofNat 64 k) (if d == 31 then 0 else low (s.r d)) l
        · rfl
        · exact ih _ _ _
      case slot d a k read =>
        cases read
        · simp only [Bool.false_eq_true,ite_false,h.writeWide]
          cases p.store64 (s.r a + BitVec.ofNat 64 k) (if d == 31 then 0 else s.r d) l
          · rfl
          · exact ih _ _ _
        · simp only [ite_true,h.readWide]
          cases p.load64 (s.r a + BitVec.ofNat 64 k) l with
          | none => rfl
          | some out => cases out;exact ih _ _ _
      case' pairD pop => cases pop
      case' storePair wide => cases wide
      all_goals
        simp only [Bool.false_eq_true,ite_false,ite_true,bind,Option.bind_map,Option.map_bind,
          h.read,h.readWide,h.write,h.writeWide,liftRight,Function.comp_def,ih]
end Route
