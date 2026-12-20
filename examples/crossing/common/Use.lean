-- @ref LLP 0049.017.014#library-trial
-- A proof library over a deterministic transition supplied by a client.
-- Lean's kernel checks the argument. Interpretation of the target is external.
namespace Use

structure Price where
  work : Nat
  reads : Nat
  output : Nat
  deriving Repr

-- One ticket per invocation even if the provider does no work. The
-- output pays at least once, with a surcharge for downstream consumption.
def Price.charge (p : Price) (rate : Nat) :=
  1 + p.work + p.reads + (rate+1) * p.output

structure Edge (σ : Type) where
  after : σ
  stop : Bool
  cost : Price

structure Contract (σ : Type) where
  pre : σ → Prop
  post : σ → Prop
  allowed : σ → Edge σ → Prop
  credit : σ → Nat
  rate : Nat

variable {σ : Type}

def Accept (c : Contract σ) (s : σ) (e : Edge σ) : Prop :=
  c.allowed s e ∧
  (if e.stop then c.post e.after else c.pre e.after) ∧
  e.cost.charge c.rate + (if e.stop then 0 else c.credit e.after) ≤ c.credit s

-- An absent step is a failure even if no bad result is observed.
def Provides (c : Contract σ) (step : σ → Option (Edge σ)) : Prop :=
  ∀ s, c.pre s → ∃ e, step s = some e ∧ Accept c s e

-- Only accepted steps. A trace is complete only when an exit is taken.
inductive Trace (c : Contract σ) (step : σ → Option (Edge σ)) :
    σ → σ → Nat → Prop
  | exit {s e} : step s = some e → c.allowed s e → e.stop = true →
    Trace c step s e.after (e.cost.charge c.rate)
  | next {s e t k} : step s = some e → c.allowed s e → e.stop = false →
    Trace c step e.after t k → Trace c step s t (e.cost.charge c.rate + k)

-- This is the client. It never unfolds a provider implementation.
theorem complete {c : Contract σ} {step : σ → Option (Edge σ)}
    (valid : Provides c step) (s : σ) (h : c.pre s) :
    ∃ t k, Trace c step s t k ∧ c.post t ∧ k ≤ c.credit s := by
  obtain ⟨e,eq,allowed,law,bound⟩ := valid s h
  cases hstop : e.stop with
  | true =>
    simp only [hstop, ite_true, Nat.add_zero] at law bound
    exact ⟨_,_,.exit eq allowed hstop,law,bound⟩
  | false =>
    simp [hstop] at law bound
    have smaller : c.credit e.after < c.credit s := by
      unfold Price.charge at bound
      omega
    obtain ⟨t,k,run,post,cost⟩ := complete valid e.after law
    exact ⟨t,_,.next eq allowed hstop run,post,by omega⟩
termination_by c.credit s

theorem retry {c : Contract σ} {s : σ} (price : Price) :
    ¬ Accept c s ⟨s,false,price⟩ := by
  rintro ⟨_,_,h⟩
  simp [Price.charge] at h
  omega

-- Same work and output maxima as the separate checks. The joint price
-- is six once the mandatory invocation is included.
example : ¬ (Price.mk 3 0 1).charge 1 ≤ 5 := by decide
example : ¬ (Price.mk 0 0 1).charge 0 ≤ 1 := by decide

-- Rights apply to bytes, even for different object names.
structure Span where
  first : Nat
  len : Nat

def Span.disjoint (a b : Span) :=
  a.len = 0 ∨ b.len = 0 ∨ a.first+a.len ≤ b.first ∨ b.first+b.len ≤ a.first

example : ¬ Span.disjoint ⟨4,8⟩ ⟨8,4⟩ := by unfold Span.disjoint; decide

-- A provider's cost cannot be recovered from return values. Feed the
-- caller the interpreter's events. Preserve repeats and empty calls.
inductive Event
  | work (n : Nat)
  | read (s : Span)
  | publish (n : Nat)

def measure : List Event → Price
  | [] => ⟨0,0,0⟩
  | .work n :: tail => let p := measure tail; { p with work := p.work+n }
  | .read s :: tail => let p := measure tail; { p with reads := p.reads+s.len }
  | .publish n :: tail => let p := measure tail; { p with output := p.output+n }

example : (measure [.read ⟨1,4⟩,.read ⟨1,4⟩]).reads = 8 := by decide

end Use
