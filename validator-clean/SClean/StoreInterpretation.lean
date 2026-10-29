import SClean.LoadInterpretation

/-!
[inferred] A store reset retains the actual post-store value of every private
word. Demanded words share one name only after byte-level equality is proved;
undemanded words keep separate source and target names.
-- @ref LLP 0002.003#34-producers — justify the checker's conservative aliasing-store reset.
-/
namespace SClean.StoreInterpretation
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation
open Expressions (Term)
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

def reset (side : Bool) (index : Nat) (after : List Nat) (values : Nat → Term) : Nat → Term := fun q =>
  if 100000 ≤ q then if q ∈ after then Symbolic.atom 5 index q else Symbolic.atom (if side then 6 else 7) index q else values q

def environment (frame : Addr) (source target : Arm64.State) : Environment := fun symbol =>
  if symbol.kind = 6 then Interpretation.view frame target symbol.location else Interpretation.view frame source symbol.location

theorem small_view (frame : Addr) (state : Arm64.State) (memory : Mem) (pc : Addr) (q : Nat) (small : q < 100000) :
    Interpretation.view frame {state with mem := memory,pc := pc} q = Interpretation.view frame state q := by
  unfold Interpretation.view SPromote.WordView.view
  by_cases stack : q = 33
  · simp only [stack,↓reduceIte]
  · simp only [stack,↓reduceIte]
    by_cases physical : q < 31
    · simp only [physical,↓reduceDIte]
    · simp only [physical,↓reduceDIte]
      by_cases flags : q = 32
      · simp only [flags,↓reduceIte]
      · simp [flags,show ¬100000 ≤ q by omega]

theorem word_equal (frame : Addr) (source target : Arm64.State) (size : Arm64.Size) (input base : Fin 31) (offset : Addr)
    (scalar : size ≠ .q) (sameAddress : source.x base = target.x base) (sameValue : source.x input = target.x input)
    (q : Nat) (privateBound : 100000 ≤ q) (allowed : valid q = true)
    (equal : Interpretation.view frame source q = Interpretation.view frame target q) :
    Interpretation.view frame (Arm64.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source) q =
      Interpretation.view frame (Arm64.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) target) q := by
  have notPhysical : ¬q < 31 := by omega
  have notFlags : q ≠ 32 := by omega
  have notStack : q ≠ 33 := by omega
  have slot : 100000 ≤ q ∧ (q-100000)%8 = 0 ∧ (q-100000)/8 < 3238 := by
    simp only [valid,SPromote.WordView.valid,Bool.or_eq_true,Bool.and_eq_true,decide_eq_true_eq,beq_iff_eq] at allowed
    rcases allowed with ((physical | flags) | slot) | stack
    · exact False.elim (notPhysical physical)
    · exact False.elim (notFlags flags)
    · exact ⟨slot.1.1,slot.1.2,slot.2⟩
    · exact False.elim (notStack stack)
  simp only [Interpretation.view,SPromote.WordView.view,notPhysical,notFlags,notStack,slot,↓reduceIte,↓reduceDIte] at equal ⊢
  exact MemoryEquality.scalar_store_word source target size input base offset scalar sameAddress sameValue _ 8 equal

theorem represents (tracked : Nat → Prop) (values : Nat → Term) (oldEnvironment : Environment)
    (index : Nat) (after : List Nat) (frame : Addr) (source target : Arm64.State)
    (side : Bool) (state next : Arm64.State)
    (stable : Stability.Values index values) (holds : Represents tracked values oldEnvironment frame state)
    (small : ∀ q, q < 100000 → Interpretation.view frame next q = Interpretation.view frame state q)
    (post : ∀ q, tracked q → valid q = true → 100000 ≤ q →
      Interpretation.view frame next q = if side then Interpretation.view frame target q else Interpretation.view frame source q)
    (equal : ∀ q ∈ after, valid q = true → 100000 ≤ q →
      Interpretation.view frame source q = Interpretation.view frame target q) :
    Represents tracked (reset side index after values)
      (extend oldEnvironment index (environment frame source target)) frame next := by
  intro q member allowed
  unfold reset
  by_cases privateWord : 100000 ≤ q
  · rw [if_pos privateWord]
    rw [post q member allowed privateWord]
    by_cases needed : q ∈ after
    · rw [if_pos needed,new_eval oldEnvironment index (environment frame source target) 5 q (by decide)]
      unfold environment
      change Interpretation.view frame source q = _
      cases side with
      | false => rfl
      | true => exact equal q needed allowed privateWord
    · rw [if_neg needed]
      cases side with
      | false =>
        simp only [Bool.false_eq_true,↓reduceIte]
        rw [new_eval oldEnvironment index (environment frame source target) 7 q (by decide)]
        rfl
      | true =>
        simp only [↓reduceIte]
        rw [new_eval oldEnvironment index (environment frame source target) 6 q (by decide)]
        rfl
  · rw [if_neg privateWord,old_eval oldEnvironment index (environment frame source target) (values q) (stable q),
      small q (by omega)]
    exact holds q member allowed

#print axioms word_equal
#print axioms represents
end SClean.StoreInterpretation
