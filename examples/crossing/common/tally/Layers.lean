-- @ref LLP 0049.017.014#carrying-a-local-step
import LocalStep
import Mapped

namespace LocalStep
open Route Lap Rows

theorem completing {s l t pc} :
    Terminal s l (some (.done t pc l)) (some (.done t pc (Layer.push s l))) := by
  rintro _ e
  cases e
  exact ⟨rfl,rfl⟩

theorem following {s l t} :
    Terminal s l (some (.next t l)) (some (.next t (Layer.push s l))) := by
  rintro _ e
  cases e
  exact ⟨rfl,rfl⟩

theorem refused {s l other} : Terminal s l none other := by
  intro _ h
  cases h

theorem counted (pc : Nat) (first : Bool) : Traced (tracing pc first) :=
  ⟨fun _ _ => rfl,fun _ _ _ _ => following,fun _ _ _ _ => completing,
    fun _ _ _ _ => rfl,fun _ _ => rfl,fun _ _ _ => rfl,fun _ _ => rfl,fun _ _ => rfl,fun _ _ _ => rfl,
    fun _ _ _ => rfl⟩

theorem observed (stops : List Nat) : Traced (Envelope.observe stops) := by
  refine ⟨fun _ _ => rfl,?_,fun _ _ _ _ => refused,
    fun _ _ _ _ => rfl,fun _ _ => rfl,fun _ _ _ => rfl,fun _ _ => rfl,fun _ _ => rfl,fun _ _ _ => rfl,
    fun _ _ _ => rfl⟩
  intro s l r act
  cases act <;> first | exact completing | exact refused

def Replay (step : Step) :=
  ∀ {r m y}, step r m = some y → ∀ s, Free s (logOf y) →
    step r (s.apply m) = some (lift s y)

theorem block (a : Image) (i n : Nat) (stops : List Nat) :
    Replay (a.block i n stops) := by
  intro r m y run s free
  exact (carry (observed (stops.map a.pc)) (a.code i n) s (n+1)
    (a.pc i) {r := r} ⟨m,[]⟩ y run free).2

theorem peer (p : Mapped.Images) : Replay (Mapped.program p).other := by
  intro r m y run s free
  exact (carry (counted (p.peer.pc 1) false) (p.peer.code 0 11) s 12
    (p.peer.pc 1) {r := r} ⟨m,[]⟩ y run free).2

structure Away (s : Layer) (r : Regs) : Prop where
  keys : ∀ a, Within (r 0) (low (r 1)) a → s.replace a = false
  bins : ∀ a, Within (r 2) (low (r 3)) a → s.replace a = false

theorem Away.move {s r t} (off : Away s r) (live : Segment.Live r t) : Away s t := by
  constructor
  · rw [live 0 (by decide),live 1 (by decide)];exact off.keys
  · rw [live 2 (by decide),live 3 (by decide)];exact off.bins

theorem clean (s : Layer) (a b v : Word) (m : Memory)
    (key : s.replace a = false) (bin : s.replace b = false) :
    Free s ⟨m,[.write b v,.read b,.read a]⟩ := by
  intro e h
  simp only [List.mem_cons,List.not_mem_nil,or_false] at h
  rcases h with rfl|rfl|rfl <;> assumption

theorem unchanged {s : Layer} {a} (h : s.replace a = false) (m : Memory) :
    s.apply m a = m a := by simp [Layer.apply,h]

theorem distribute {s : Layer} {b} (bin : s.replace b = false) (m : Memory) (v : Word) :
    s.apply (put m b v) = put (s.apply m) b v := by
  funext x
  by_cases h : x = b
  · subst x; simp [put,Layer.apply,bin]
  · simp [put,Layer.apply,h]

def edit (a base : Word) (m : Memory) : Log :=
  let b := base + low (m a)*4
  let v := low (low (m b)+1)
  ⟨put m b v,[.write b v,.read b,.read a]⟩

theorem transaction {s : Layer} {a base m} (readable : s.replace a = false)
    (writable : s.replace (base+low (m a)*4) = false) :
    Free s (edit a base m) ∧ s.push (edit a base m) = edit a base (s.apply m) := by
  refine ⟨clean _ _ _ _ _ readable writable,?_⟩
  simp only [Layer.push,edit,unchanged readable,unchanged writable,distribute writable]

-- Lift an existing O2 loop derivation without recomputing its result.
theorem scalar {step : Step} (repeatable : Replay step)
    (lawful : ∀ r m, step r m = some (law r m)) {s r m n final}
    (path : Completed step r m n final) (off : Away s r) :
    Completed step r (s.apply m) n (s.apply final) := by
  induction path with
  | done edge => exact .done (repeatable edge s (by intro _ h;cases h))
  | @next r m t n final edge key bin _ ih =>
    have readOK := off.keys _ key
    have writeOK := off.bins _ bin
    have tx := transaction readOK writeOK
    have live : Segment.Live r t := by
      have real := edge
      rw [lawful,law] at real
      split at real
      · rw [←(Outcome.next.inj (Option.some.inj real)).1]
        intro i h
        simp [change,show i ≠ 8 by omega,show i ≠ 9 by omega,show i ≠ 10 by omega]
      · cases real
    have next := repeatable edge s tx.1
    have eq : s.push (effect r m) = effect r (s.apply m) := tx.2
    change _ = some (Outcome.next t (s.push (effect r m))) at next
    rw [eq] at next
    refine .next next key ?_ ?_
    · rw [unchanged readOK];exact bin
    rw [←eq]
    exact ih (off.move live)

end LocalStep
