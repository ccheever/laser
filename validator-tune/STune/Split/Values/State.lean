import STune.Split.Values.Stability
import SClean.StoreInterpretation

/-!
[inferred] Loads denote actual bytes and preserve earlier symbolic meanings.
Indexed addressing uses the same read/write semantics as offset addressing;
only the address expression differs.
-- @ref LLP 0002.003#34-producers — interpret actual scalar memory instructions.
-/
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def plain (mode : Address) : Prop := ∃ offset, mode = .offset offset ∨ ∃ r ext amount, mode = .reg r ext amount

def loadValue (state : Arm64.State) (size : Arm64.Size) (base : Reg) (mode : Address) : Addr :=
  (state.mem.readLE (Arm64.address state base mode).1 size.bytes).setWidth 64

theorem plain_writeback (state : Arm64.State) (base : Reg) (mode : Address) (form : plain mode) :
    (Arm64.address state base mode).2 = none := by
  obtain ⟨offset,form | ⟨r,ext,amount,form⟩⟩ := form <;> subst mode <;> rfl

theorem load_state (state : Arm64.State) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (scalar : size ≠ .q) (form : plain mode) :
    Arm64.exec (.memory true size rt rn mode) state =
      {state.writeX rt (loadValue state size rn mode) with pc := state.pc+4} := by
  have wb := plain_writeback state rn mode form
  cases size <;> first | contradiction | skip
  all_goals
    change {Arm64.writeback (state.writeX rt _) rn (Arm64.address state rn mode).2 with pc := state.pc+4} = _
    rw [wb]
    rfl

theorem store_state (state : Arm64.State) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (scalar : size ≠ .q) (form : plain mode) :
    Arm64.exec (.memory false size rt rn mode) state =
      {state with mem := (state.mem.writeLE (Arm64.address state rn mode).1 size.bytes
        ((state.readX rt).setWidth (8*size.bytes))), pc := state.pc+4} := by
  have wb := plain_writeback state rn mode form
  cases size <;> first | contradiction | skip
  all_goals
    change {(Arm64.writeback {state with mem := state.mem.writeLE (Arm64.address state rn mode).1 _ (((state.readX rt).setWidth 128).setWidth _)} rn (Arm64.address state rn mode).2) with pc := state.pc+4} = _
    rw [wb]
    simp only [Arm64.writeback]
    congr 1
    all_goals exact congrArg (state.mem.writeLE (Arm64.address state rn mode).1 _) (BitVec.setWidth_setWidth_of_le _ (by decide))

theorem ordinary_valid (q : Nat) (ordinary : Ordinary q) (valid : SClean.Interpretation.valid q = true) :
    q < 31 ∨ q = 32 ∨ q = 33 := by
  simp only [SClean.Interpretation.valid,SPromote.WordView.valid,Bool.or_eq_true,
    Bool.and_eq_true,decide_eq_true_eq,beq_iff_eq] at valid
  rcases valid with ((physical | flags) | privateWord) | stack
  · exact Or.inl physical
  · exact Or.inr (Or.inl flags)
  · have small := ordinary.1; omega
  · exact Or.inr (Or.inr stack)

theorem interpretation_view (state : Arm64.State) (q : Nat) (ordinary : Ordinary q) :
    SClean.Interpretation.view 0 state q = SClean.Expressions.view state q := by
  have small := ordinary.1
  unfold SClean.Interpretation.view SPromote.WordView.view SClean.Expressions.view
  by_cases stack : q = 33
  · subst q; simp
  · simp only [stack,↓reduceIte]
    split
    · rfl
    · split
      · rfl
      · simp [show ¬100000 ≤ q by omega]

theorem write_view (state : Arm64.State) (rt : Reg) (value : Addr) (q : Nat)
    (valid : q < 31 ∨ q = 32 ∨ q = 33) :
    SClean.Expressions.view (state.writeX rt value) q =
      if q = rt.toNat then value else SClean.Expressions.view state q := by
  by_cases physical : rt.toNat < 31
  · rcases valid with register | rfl | rfl
    · simp [SClean.Expressions.view,Arm64.State.writeX,physical,register]
    · simp [SClean.Expressions.view,Arm64.State.writeX,physical,show 32 ≠ rt.toNat by omega]
    · simp [SClean.Expressions.view,Arm64.State.writeX,physical,show 33 ≠ rt.toNat by omega]
  · have isZero : rt.toNat = 31 := by have := rt.isLt; omega
    have other : q ≠ rt.toNat := by rcases valid with h | rfl | rfl <;> omega
    simp [Arm64.State.writeX,physical,other]

theorem load_view (state : Arm64.State) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (scalar : size ≠ .q) (form : plain mode) (q : Nat)
    (valid : q < 31 ∨ q = 32 ∨ q = 33) :
    SClean.Expressions.view (Arm64.exec (.memory true size rt rn mode) state) q =
      if q = rt.toNat then loadValue state size rn mode else SClean.Expressions.view state q := by
  rw [load_state state size rt rn mode scalar form]
  have pcView : SClean.Expressions.view
      {state.writeX rt (loadValue state size rn mode) with pc := state.pc+4} q =
      SClean.Expressions.view (state.writeX rt (loadValue state size rn mode)) q := by
    unfold SClean.Expressions.view
    split <;> first | rfl | (split <;> first | rfl | (split <;> rfl))
  rw [pcView,write_view state rt _ q valid]

theorem holds_extend (values : Nat → Term) (environment : Environment) (index : Nat)
    (state : Arm64.State) (new : Environment) (stable : ∀ q, Ordinary q → SClean.Interpretation.Stable index (values q))
    (holds : Holds values environment state) :
    Holds values (SClean.Interpretation.extend environment index new) state := by
  intro q member valid
  rw [SClean.Interpretation.old_eval environment index new (values q) (stable q member)]
  exact holds q member valid

theorem load_holds (values : Nat → Term) (environment : Environment) (index : Nat)
    (state : Arm64.State) (new : Environment) (stable : ∀ q, Ordinary q → SClean.Interpretation.Stable index (values q))
    (holds : Holds values environment state) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (scalar : size ≠ .q) (form : plain mode)
    (actual : new ⟨2,index,0⟩ = loadValue state size rn mode) :
    Holds (Replay.update values rt.toNat (Replay.atom 2 index 0))
      (SClean.Interpretation.extend environment index new)
      (Arm64.exec (.memory true size rt rn mode) state) := by
  intro q ordinary valid
  rw [interpretation_view _ q ordinary,load_view state size rt rn mode scalar form q
    (ordinary_valid q ordinary valid)]
  unfold Replay.update
  split
  · rw [show Replay.atom 2 index 0 = SClean.Symbolic.atom 2 index 0 from rfl,
      SClean.Interpretation.new_eval environment index new 2 0 (by decide)]
    exact actual
  · rw [SClean.Interpretation.old_eval environment index new (values q) (stable q ordinary)]
    exact (holds q ordinary valid).trans (interpretation_view state q ordinary)

#print axioms load_holds
end STune.Split.Values
