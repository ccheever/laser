-- @ref LLP 0049.017.010.003#following-values-across-register-choices
import Observation
import Move
namespace ArmBlock.Values
set_option maxHeartbeats 2000000
set_option maxRecDepth 8192

abbrev Rel := Nat → State → Nat → State → Prop

-- Every matching point is evaluated using the actual states reached.
-- Only the next effects must synchronize. A register can be reused
-- immediately after its last use on either side.
def both (next : Rel) (i : Nat) (s : State) (j : Nat) (t : State) : Head → Head → Prop
  | .pure k x, _ => next k x j t
  | .fork b y n, .fork c z m =>
    b = c ∧ (b = true → next y s z t) ∧ (b = false → next n s m t)
  | .read d a b, .read f u v =>
    a = u ∧ s.result = t.result ∧ s.r a + s.r b = t.r u + t.r v ∧
    ∀ value, value < 256 → next (i+1) (s.set d value) (j+1) (t.set f value)
  | .write d a off, .write f u delta =>
    s.result = t.result ∧ s.r a = t.r u ∧ s.low d = t.low f ∧
    next (i+1) (s.set a (off.get s (s.r a))) (j+1) (t.set u (delta.get t (t.r u)))
  -- @ref LLP 0050.001.008#one-contract-across-store-schedules
  -- A post-index edit may become an offset store. The replay
  -- theorem separately requires exclusion of the return slot.
  | .write d a off, .output wide f u delta =>
    wide = false ∧ s.result = t.result ∧ X (s.r a) = delta.get t (t.r u) ∧
    s.low d = t.low f ∧ next (i+1) (s.set a (off.get s (s.r a))) (j+1) t
  | .pair d b a off, .pair f v u delta =>
    s.result = t.result ∧ off.get s (s.r a) = delta.get t (t.r u) ∧
    s.v d = t.v f ∧ s.v b = t.v v ∧ next (i+1) s (j+1) t
  | .output wide d a off, .output wide' f u delta =>
    wide = wide' ∧ s.result = t.result ∧ off.get s (s.r a) = delta.get t (t.r u) ∧
    let x := if wide then X (s.r d) else s.low d
    x = (if wide then X (t.r f) else t.low f) ∧
    let publish := next (i+1) {s with result := some x} (j+1) {t with result := some x}
    if wide then publish else publish ∧ next (i+1) s (j+1) t
  | .ret, .ret => s.result = t.result ∧ s.r 0 = t.r 0
  | _, _ => False

theorem mono {a b : Rel} {i s j t x y} (h : both a i s j t x y)
    (go : ∀ p u q v, a p u q v → b p u q v) : both b i s j t x y := by
  cases x <;> cases y <;> try contradiction
  all_goals first | exact go _ _ _ _ h | exact h | skip
  all_goals
    simp only [both] at h ⊢
    grind

structure Cuts where
  meets : Nat → Nat → Bool
  holds : Rel

-- Right-only progress cannot justify a cut. A cut may close only
-- after consuming a source instruction. Both recursive calls cost
-- one unit of search fuel, including every target-only jump.
def wp (l r : Path.Code) (cut : Cuts) : Nat → Bool → Rel
  | 0, _, _, _, _, _ => False
  | n+1, progress, i, s, j, t =>
    if progress && cut.meets i j then cut.holds i s j t else
    let x := observe i s (l[i]?.join)
    let y := observe j t (r[j]?.join)
    match y with
    | .pure k u => wp l r cut n false i s k u
    | _ => both (wp l r cut n true) i s j t x y


variable {l r : Words} {cut : Cuts} {i j n : Nat} {s t : State}
abbrev start (l r : Words) (cut : Cuts) := wp (Path.decodeAll l) (Path.decodeAll r) cut

def Valid (l r : Words) (cut : Cuts) :=
  ∀ i s j t, cut.meets i j = true → cut.holds i s j t →
    ∃ fuel, start l r cut fuel false i s j t

def Related (l r : Words) (cut : Cuts) : Rel :=
  fun i s j t => ∃ fuel, start l r cut fuel false i s j t

def Certifies (l r : Words) := ∃ cut, Valid l r cut ∧ ∀ s, Related l r cut 0 s 0 s

theorem more (ok : Valid l r cut) (h : start l r cut n true i s j t) :
    Related l r cut i s j t := by
  cases n with
  | zero => contradiction
  | succ n =>
    by_cases c : cut.meets i j = true
    · exact ok i s j t c (by simpa only [start,wp,c,Bool.and_true,ite_true] using h)
    exact ⟨n+1,by simpa only [start,wp,Bool.true_and,Bool.false_and,c,
      Bool.false_eq_true,ite_false] using h⟩

def Agree (l r : Words) (post : Rel) : Rel :=
  fun i s j t => both post i s j t (observe i s (fetch l i)) (observe j t (fetch r j))

theorem expose (ok : Valid l r cut) (h : Related l r cut i s j t) :
    ∃ k u, Route.Lead r j t k u ∧ Agree l r (Related l r cut) i s k u := by
  obtain ⟨fuel,h⟩ := h
  induction fuel generalizing j t with
  | zero => contradiction
  | succ fuel ih =>
    rw [start,wp,Path.lookup,Path.lookup] at h
    simp only [Bool.false_and,Bool.false_eq_true,ite_false] at h
    split at h
    · rename_i k u eq
      obtain ⟨op,f,go⟩ := pureStep eq
      obtain ⟨_,_,lead,rest⟩ := ih h
      exact ⟨_,_,.step f go lead,rest⟩
    · exact ⟨_,_,.same,mono h (fun _ _ _ _ p => more ok p)⟩
end ArmBlock.Values
