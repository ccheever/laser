import SClean.Scalar

/-!
[inferred] Connect the symbolic compiler to actual execution. This shared
rule is proved once for each instruction family, independent of any lexer PC.
-- @ref LLP 0002.003#34-producers — symbolic value calculations are rederived from the existing executable ISA.
-/
namespace SClean.Scalar
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

def core (instruction : Arm64.Instr) (state : Arm64.State) : Arm64.State :=
  match instruction with
  | .addSub w sub flags rd rn rhs => execAdd state w sub flags rd rn rhs
  | .logical w kind invert rd rn rhs => execLogical state w kind invert rd rn rhs
  | .moveWide w kind rd immediate amount => execMoveWide state w kind rd immediate amount
  | .bitfield w signed rd rn rotate top => execBitfield state w signed rd rn rotate top
  | .shiftVar w kind rd rn rm =>
    let amount := (state.read w rm) &&& BitVec.ofNat w.bits (w.bits-1)
    state.write w rd (Arm64.shift kind (state.read w rn) amount.toNat)
  | .multiply w sub rd rn rm ra =>
    let product := state.read w rn * state.read w rm
    state.write w rd (if sub then state.read w ra-product else state.read w ra+product)
  | .select w kind rd rn rm condition =>
    let rhs := state.read w rm
    let other := match kind with | .csel => rhs | .csinc => rhs+1 | .csinv => ~~~rhs | .csneg => -rhs
    state.write w rd (if Arm64.condition state.flags condition then state.read w rn else other)
  | .bit w kind rd rn => execBit state w kind rd rn
  | _ => state

theorem core_view (instruction : Arm64.Instr) (state : Arm64.State)
    (eligible : SPromote.PureSound.supported instruction = true) (q : Nat) :
    view (core instruction state) q = view (Arm64.exec instruction state) q := by
  cases instruction <;> simp only [SPromote.PureSound.supported] at eligible <;>
    first | contradiction | rfl

theorem execution (instruction : Arm64.Instr) (values : Nat → Term) (environment : Variable → Addr)
    (state : Arm64.State) (action : Action) (compiled : compile instruction values = some action)
    (holds : Holds values environment state) :
    action.eval environment state = core instruction state := by
  have reads := read_eval values environment state holds
  have operands := operand_eval values environment state holds
  have flagValue : (values 32).eval environment = SPromote.WordView.flagsWord state.flags := holds 32 (by simp)
  cases instruction <;> simp only [compile] at compiled
  case addSub width subtract flags rd rn rhs =>
    cases compiled
    cases flags <;>
      simp [Action.eval,apply_eval,Operation.eval,reads,operands,core,Arm64.execAdd,Arm64.State.read,Arm64.State.write,flags_roundtrip] <;> (repeat' apply And.intro) <;> rfl
  case logical width kind invert rd rn rhs =>
    cases compiled
    cases kind <;>
      simp [Action.eval,apply_eval,Operation.eval,reads,operands,core,Arm64.execLogical,Arm64.State.read,Arm64.State.write,flags_roundtrip] <;> (repeat' apply And.intro) <;> rfl
  case moveWide width kind rd immediate amount =>
    cases compiled
    cases kind <;>
      simp [Action.eval,apply_eval,Operation.eval,reads,core,Arm64.execMoveWide,Arm64.State.read,Arm64.State.write] <;> (repeat' apply And.intro) <;> rfl
  case bitfield width signed rd rn rotate top =>
    cases compiled
    simp [Action.eval,apply_eval,Operation.eval,reads,core,Arm64.execBitfield,Arm64.State.read,Arm64.State.write] <;> (repeat' apply And.intro) <;> rfl
  case shiftVar width kind rd rn rm =>
    cases compiled
    simp [Action.eval,apply_eval,Operation.eval,reads,core,Arm64.State.read,Arm64.State.write] <;> (repeat' apply And.intro) <;> rfl
  case multiply width subtract rd rn rm ra =>
    cases compiled
    simp [Action.eval,apply_eval,Operation.eval,reads,core,Arm64.State.read,Arm64.State.write] <;> (repeat' apply And.intro) <;> rfl
  case select width kind rd rn rm condition =>
    cases compiled
    simp [Action.eval,apply_eval,Operation.eval,reads,flagValue,flags_roundtrip,core,Arm64.State.read,Arm64.State.write] <;> (repeat' apply And.intro) <;> rfl
  case bit width kind rd rn =>
    cases compiled
    simp [Action.eval,apply_eval,Operation.eval,reads,core,Arm64.execBit,Arm64.State.read,Arm64.State.write] <;> (repeat' apply And.intro) <;> rfl
  all_goals first | contradiction | rfl | (repeat' constructor <;> rfl)

theorem compile_holds (instruction : Arm64.Instr) (values : Nat → Term) (environment : Variable → Addr)
    (state : Arm64.State) (action : Action) (compiled : compile instruction values = some action)
    (holds : Holds values environment state) :
    Holds (action.run values) environment (Arm64.exec instruction state) := by
  have result := action_holds action values environment state holds (compiled_flags instruction values action compiled environment)
  rw [execution instruction values environment state action compiled holds] at result
  have eligible : SPromote.PureSound.supported instruction = true := by
    cases instruction <;> simp only [compile] at compiled <;> first | contradiction | rfl
  intro q valid
  exact (result q valid).trans (core_view instruction state eligible q)

#print axioms execution
#print axioms compile_holds
end SClean.Scalar
