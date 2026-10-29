import STune.Split.Memory.Steps
import SClean.LoadDemand
import SClean.StackRows

/-!
[inferred] The local replay interprets only demanded scalar locations. A load
extends the common valuation with its actual read, after read equality is
proved; indexed addressing consumes only its declared base and index inputs.
-- @ref LLP 0002.003#34-producers — carry meanings of live values through routed instructions.
-/
namespace STune.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
open SClean.Interpretation
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def tracked (live : List Nat) (q : Nat) : Prop := (q < 31 ∧ q ∈ live) ∨ q = 32 ∨ q = 33

abbrev Represents (live : List Nat) (values : Nat → Term) (environment : Environment)
    (frame : Addr) (state : Arm64.State) :=
  SClean.Interpretation.Represents (tracked live) values environment frame state

def Meaning (frame base : Addr) (leftLive rightLive : List Nat) (values : Symbolic.Pair)
    (source target : Arm64.State) : Prop :=
  ∃ environment : Environment, environment ⟨3,0,0⟩ = base ∧
    Represents leftLive values.source environment frame source ∧
    Represents rightLive values.target environment frame target

theorem represented_register (live : List Nat) (values : Nat → Term) (environment : Environment)
    (frame : Addr) (state : Arm64.State) (holds : Represents live values environment frame state)
    (register : Fin 31) (member : register.val ∈ live) :
    (values register.val).eval environment = state.x register := by
  have value := holds register.val (Or.inl ⟨register.isLt,member⟩)
    (by simp [SClean.Interpretation.valid,SPromote.WordView.valid,register.isLt])
  simpa only [SClean.Interpretation.view,show register.val ≠ 33 by have := register.isLt; omega,
    ↓reduceIte,SPromote.WordView.view,register.isLt,↓reduceDIte] using value

theorem represented_read (live : List Nat) (values : Nat → Term) (environment : Environment)
    (frame : Addr) (state : Arm64.State) (holds : Represents live values environment frame state)
    (register : Reg) (stack : Bool)
    (member : register.toNat < 31 → register.toNat ∈ live) :
    (SClean.Expressions.read values register stack).eval environment = state.readX register stack := by
  unfold SClean.Expressions.read Arm64.State.readX
  by_cases physical : register.toNat < 31
  · simp only [physical,↓reduceIte,↓reduceDIte]
    exact represented_register live values environment frame state holds ⟨register.toNat,physical⟩ (member physical)
  · simp only [physical,↓reduceIte,↓reduceDIte]
    cases stack with
    | false => rfl
    | true =>
      have value := holds 33 (Or.inr (Or.inr rfl)) (by decide +kernel)
      simpa only [SClean.Interpretation.view,↓reduceIte] using value

theorem address_live (live : List Nat) (values : Nat → Term) (environment : Environment)
    (frame : Addr) (state : Arm64.State) (holds : Represents live values environment frame state)
    (base : Reg) (mode : Address) (term : Term)
    (baseMember : base.toNat < 31 → base.toNat ∈ live)
    (indexMember : ∀ register extension amount, mode = .reg register extension amount →
      register.toNat < 31 → register.toNat ∈ live)
    (checked : Symbolic.address base mode values = some term) :
    term.eval environment = (Arm64.address state base mode).1 := by
  cases mode with
  | offset off =>
    by_cases isZero : off = 0
    · subst off
      simp only [Symbolic.address,↓reduceIte,Option.some.injEq] at checked
      subst term
      simp [Arm64.address,represented_read live values environment frame state holds base true baseMember]
    · simp only [Symbolic.address,isZero,↓reduceIte,Option.some.injEq] at checked
      subst term
      simp [Symbolic.norm,Term.normalize_eval,apply_eval,Operation.eval,Arm64.Width.bits,Term.eval,
        represented_read live values environment frame state holds base true baseMember,Arm64.address,Lower.add_value]
  | reg register extension amount =>
    have index := represented_read live values environment frame state holds register false (indexMember register extension amount rfl)
    cases extension <;> simp only [Symbolic.address] at checked
    all_goals first | contradiction | skip
    cases checked
    simp [Symbolic.norm,Term.normalize_eval,apply_eval,Operation.eval,Arm64.Width.bits,Arm64.shift,
      represented_read live values environment frame state holds base true baseMember,index,
      Arm64.address,Arm64.extend,Lower.add_value]
  | pre off | post off => contradiction

def loadValue (state : Arm64.State) (size : Size) (base : Reg) (mode : Address) : Addr :=
  (state.mem.readLE (Arm64.address state base mode).1 size.bytes).setWidth 64

theorem load_view (frame : Addr) (state : Arm64.State) (size : Size)
    (destination : Fin 31) (base : Reg) (mode : Address)
    (scalar : size ≠ .q) (modePlain : plain mode) (q : Nat) :
    SClean.Interpretation.view frame (Arm64.exec (.memory true size (Recipe.reg destination) base mode) state) q =
      (if q = destination.val then loadValue state size base mode else SClean.Interpretation.view frame state q) := by
  have notVector : (size == Size.q) = false := by cases size <;> first | rfl | contradiction
  simp only [Lower.exec_memory,Arm64.execMemory,notVector,↓reduceIte,
    address_plain state base mode modePlain,Arm64.writeback]
  exact SClean.AssignmentInterpretation.view frame state destination (loadValue state size base mode) q

theorem load_represents (before after : List Nat) (values : Nat → Term) (environment : Environment)
    (index : Nat) (stable : SClean.Stability.Values index values) (frame : Addr) (state : Arm64.State)
    (holds : Represents before values environment frame state) (size : Size)
    (destination : Fin 31) (base : Reg) (mode : Address) (scalar : size ≠ .q) (modePlain : plain mode)
    (new : Environment)
    (carried : ∀ q, tracked after q → q ≠ destination.val → tracked before q)
    (read : tracked after destination.val → new ⟨2,index,0⟩ = loadValue state size base mode) :
    Represents after (SClean.Symbolic.update values destination.val (SClean.Symbolic.atom 2 index 0))
      (extend environment index new) frame (Arm64.exec (.memory true size (Recipe.reg destination) base mode) state) := by
  intro q member allowed
  rw [load_view frame state size destination base mode scalar modePlain]
  unfold SClean.Symbolic.update
  by_cases hit : q = destination.val
  · subst q
    simp only [↓reduceIte]
    exact (new_eval environment index new 2 0 (by decide)).trans (read member)
  · simp only [hit,↓reduceIte,old_eval environment index new (values q) (stable q)]
    exact holds q (carried q member hit) allowed

#print axioms address_live
#print axioms load_represents
end STune.Split.Memory
