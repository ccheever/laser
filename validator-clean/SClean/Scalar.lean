import SClean.Expressions

/-!
[inferred] Compile scalar Arm64 effects to checked expressions, reading all
operands before either the GP or flag write. This is independent of sites.
-- @ref LLP 0002.003#34-producers — reuse the fixed ISA semantics for symbolic forwarding.
-/
namespace SClean.Scalar
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

def set (values : Nat → Term) (location : Nat) (value : Term) : Nat → Term :=
  fun q => if q = location then value else values q

def write (values : Nat → Term) (destination : Reg) (value : Term) (stack : Bool) : Nat → Term :=
  if destination.toNat < 31 then set values destination.toNat value
  else if stack then set values 33 value else values

structure Action where
  destination : Reg
  stack : Bool
  value : Term
  flags : Option Term
  deriving Repr

def Action.run (action : Action) (values : Nat → Term) : Nat → Term :=
  let next := write values action.destination action.value action.stack
  match action.flags with | none => next | some flags => set next 32 flags

def Action.eval (action : Action) (environment : Variable → Addr) (state : Arm64.State) : Arm64.State :=
  let next := state.writeX action.destination (action.value.eval environment) action.stack
  match action.flags with
  | none => next
  | some flags => {next with flags := flagsOfBits ((flags.eval environment).setWidth 4)}

/-- Pure GP effects, including SP and zero-register corner cases. -/
def compile (instruction : Arm64.Instr) (values : Nat → Term) : Option Action :=
  match instruction with
  | .addSub width subtract flags rd rn rhs =>
    let stack := match rhs with | .shifted .. => false | _ => true
    let lhs := read values rn stack
    let rhs := operand values width rhs
    some ⟨rd,stack && !flags,apply (.add width subtract false) lhs rhs,
      if flags then some (apply (.add width subtract true) lhs rhs) else none⟩
  | .logical width kind invert rd rn rhs =>
    let stack := match rhs with | .imm _ => kind != .ands | _ => false
    let lhs := read values rn
    let rhs := operand values width rhs
    some ⟨rd,stack,apply (.logic width kind invert false) lhs rhs,
      if kind == .ands then some (apply (.logic width kind invert true) lhs rhs) else none⟩
  | .moveWide width kind rd immediate amount =>
    some ⟨rd,false,apply (.wide width kind immediate amount) (read values rd),none⟩
  | .bitfield width signed rd rn rotate top =>
    some ⟨rd,false,apply (.field width signed rotate top) (read values rn),none⟩
  | .shiftVar width kind rd rn rm =>
    some ⟨rd,false,apply (.shiftVar width kind) (read values rn) (read values rm),none⟩
  | .multiply width subtract rd rn rm ra =>
    some ⟨rd,false,apply (.multiply width subtract) (read values rn) (read values rm) (read values ra),none⟩
  | .select width kind rd rn rm condition =>
    some ⟨rd,false,apply (.select width kind condition) (read values rn) (read values rm) zero (values 32),none⟩
  | .bit width kind rd rn =>
    some ⟨rd,false,apply (.bit width kind) (read values rn),none⟩
  | _ => none

private theorem write_eval (values : Nat → Term) (environment : Variable → Addr) (state : Arm64.State)
    (holds : Holds values environment state) (rd : Reg) (value : Term) (stack : Bool) :
    Holds (write values rd value stack) environment (state.writeX rd (value.eval environment) stack) := by
  intro q valid
  by_cases physical : rd.toNat < 31
  · unfold write
    rw [if_pos physical]
    by_cases same : q = rd.toNat
    · subst q
      simp [set,view,Arm64.State.writeX,physical]
    · have before := holds q valid
      rcases valid with register | rfl | rfl
      · simp [set,same,view,register,Arm64.State.writeX,physical,before]
      · simpa [set,view,Arm64.State.writeX,physical,show 32 ≠ rd.toNat by omega,show 33 ≠ rd.toNat by omega] using before
      · simpa [set,view,Arm64.State.writeX,physical,show 32 ≠ rd.toNat by omega,show 33 ≠ rd.toNat by omega] using before
  · unfold write
    rw [if_neg physical]
    cases stack with
    | false => simpa [Arm64.State.writeX,physical] using holds q valid
    | true =>
      by_cases same : q = 33
      · subst q
        simp [set,view,Arm64.State.writeX,physical]
      · have before := holds q valid
        rcases valid with register | rfl | rfl
        · simp [set,same,view,register,Arm64.State.writeX,physical,before]
        · simpa [set,view,Arm64.State.writeX,physical,show 32 ≠ rd.toNat by omega,show 33 ≠ rd.toNat by omega] using before
        · contradiction

/-- The flags term must encode a real Flags value. Arbitrary 64-bit terms are
not silently identified with their four-bit truncation. -/
theorem action_holds (action : Action) (values : Nat → Term) (environment : Variable → Addr) (state : Arm64.State)
    (holds : Holds values environment state)
    (validFlags : ∀ term, action.flags = some term → ∃ flags, term.eval environment = SPromote.WordView.flagsWord flags) :
    Holds (action.run values) environment (action.eval environment state) := by
  have written := write_eval values environment state holds action.destination action.value action.stack
  cases flags : action.flags with
  | none => simpa [Action.run,Action.eval,flags] using written
  | some term =>
    obtain ⟨newFlags,value⟩ := validFlags term flags
    intro q valid
    by_cases same : q = 32
    · subst q
      simp [Action.run,Action.eval,flags,set,view,value,flags_roundtrip]
    · have before := written q valid
      rcases valid with register | rfl | rfl
      · simpa [Action.run,Action.eval,flags,set,same,view,register] using before
      · contradiction
      · simpa [Action.run,Action.eval,flags,set,same,view] using before

/-- All compiler-produced flag terms are canonical flag words. -/
theorem compiled_flags (instruction : Arm64.Instr) (values : Nat → Term) (action : Action)
    (compiled : compile instruction values = some action) (environment : Variable → Addr) :
    ∀ term, action.flags = some term → ∃ flags, term.eval environment = SPromote.WordView.flagsWord flags := by
  cases instruction <;> simp only [compile] at compiled
  case addSub width subtract flags rd rn rhs =>
    cases flags <;> cases compiled
    · intro term impossible; contradiction
    · intro term equal
      cases equal
      simp only [apply_eval,Operation.eval,↓reduceIte]
      exact ⟨_,rfl⟩
  case logical width kind invert rd rn rhs =>
    cases kind <;> cases compiled
    all_goals
      intro term equal
      first
      | contradiction
      | (cases equal
         simp only [apply_eval,Operation.eval,↓reduceIte]
         exact ⟨_,rfl⟩)
  all_goals
    first
    | contradiction
    | (cases compiled; intro term equal; contradiction)

#print axioms action_holds
#print axioms compiled_flags
end SClean.Scalar
