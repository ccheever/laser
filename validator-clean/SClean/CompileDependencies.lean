import SClean.OrdinaryInterpretation

/-!
[inferred] Complete dead inputs with their actual values before applying the
whole-state scalar theorem. Compiler output equality needs only declared reads,
plus SP, rather than interpretations for every physical register.
-- @ref LLP 0002.003#34-producers — discharge pure instruction semantics under backwards demand.
-/
namespace SClean.CompileDependencies
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def EqualOn (inputs : List Nat) (left right : Nat → Term) (environment : Environment) : Prop :=
  ∀ q ∈ inputs, (left q).eval environment = (right q).eval environment

theorem read (inputs : List Nat) (left right : Nat → Term) (environment : Environment)
    (equal : EqualOn inputs left right environment) (stack : (left 33).eval environment = (right 33).eval environment)
    (register : Reg) (useStack : Bool) (included : ∀ q ∈ SPromote.Static.register register, q ∈ inputs) :
    (Expressions.read left register useStack).eval environment = (Expressions.read right register useStack).eval environment := by
  unfold Expressions.read
  by_cases physical : register.toNat < 31
  · simp only [physical,↓reduceIte]
    exact equal register.toNat (included register.toNat (by simp [SPromote.Static.register,physical]))
  · cases useStack <;> simp [physical,stack]

theorem operand (inputs : List Nat) (left right : Nat → Term) (environment : Environment)
    (equal : EqualOn inputs left right environment) (stack : (left 33).eval environment = (right 33).eval environment)
    (width : Arm64.Width) (rhs : Arm64.Operand) (included : ∀ q ∈ SPromote.Static.operand rhs, q ∈ inputs) :
    (Expressions.operand left width rhs).eval environment = (Expressions.operand right width rhs).eval environment := by
  cases rhs with
  | imm value => rfl
  | shifted register kind amount | extended register kind amount =>
    simp only [Expressions.operand,apply_eval,read inputs left right environment equal stack register false included]

def Evaluated (action : Scalar.Action) (environment : Environment) : Reg × Bool × Addr × Option Addr :=
  (action.destination,action.stack,action.value.eval environment,action.flags.map (Term.eval environment))

theorem action (instruction : Instr) (summary : SPromote.Static.Effects)
    (left right : Nat → Term) (a b : Scalar.Action) (environment : Environment)
    (summaryEq : SPromote.Static.effects instruction = some summary)
    (compiledLeft : Scalar.compile instruction left = some a) (compiledRight : Scalar.compile instruction right = some b)
    (equal : EqualOn summary.uses left right environment)
    (stack : (left 33).eval environment = (right 33).eval environment) : Evaluated a environment = Evaluated b environment := by
  cases instruction <;> simp only [Scalar.compile] at compiledLeft compiledRight
  case addSub width subtract flags rd rn rhs =>
    cases compiledLeft; cases compiledRight
    have uses := SPromote.PureSound.input_subsets summary _ _ summaryEq
    have lhs := fun sp => read summary.uses left right environment equal stack rn sp (fun q member => uses q (List.mem_append_left _ member))
    have rhs := operand summary.uses left right environment equal stack width rhs (fun q member => uses q (List.mem_append_right _ member))
    cases flags <;> simp [Evaluated,apply_eval,lhs,rhs]
  case logical width kind invert rd rn rhs =>
    cases compiledLeft; cases compiledRight
    have uses := SPromote.PureSound.input_subsets summary _ _ summaryEq
    have lhs := read summary.uses left right environment equal stack rn false (fun q member => uses q (List.mem_append_left _ member))
    have rhs := operand summary.uses left right environment equal stack width rhs (fun q member => uses q (List.mem_append_right _ member))
    cases kind <;> simp [Evaluated,apply_eval,lhs,rhs]
  case moveWide width kind rd immediate amount =>
    cases compiledLeft; cases compiledRight
    cases kind with
    | movz | movn => simp [Evaluated,apply_eval,Operation.eval]
    | movk =>
      have uses := SPromote.PureSound.input_subsets summary _ _ summaryEq
      have value := read summary.uses left right environment equal stack rd false uses
      simp [Evaluated,apply_eval,value]
  case bitfield width signed rd rn rotate top =>
    cases compiledLeft; cases compiledRight
    have uses := SPromote.PureSound.input_subsets summary _ _ summaryEq
    have value := read summary.uses left right environment equal stack rn false uses
    simp [Evaluated,apply_eval,value]
  case shiftVar width kind rd rn rm =>
    cases compiledLeft; cases compiledRight
    have uses := SPromote.PureSound.input_subsets summary _ _ summaryEq
    have lhs := read summary.uses left right environment equal stack rn false (fun q member => uses q (List.mem_append_left _ member))
    have rhs := read summary.uses left right environment equal stack rm false (fun q member => uses q (List.mem_append_right _ member))
    simp [Evaluated,apply_eval,lhs,rhs]
  case multiply width subtract rd rn rm ra =>
    cases compiledLeft; cases compiledRight
    have uses := SPromote.PureSound.input_subsets summary _ _ summaryEq
    have lhs := read summary.uses left right environment equal stack rn false (fun q member => uses q (by simp only [List.mem_append]; exact Or.inl (Or.inl member)))
    have rhs := read summary.uses left right environment equal stack rm false (fun q member => uses q (by simp only [List.mem_append]; exact Or.inl (Or.inr member)))
    have acc := read summary.uses left right environment equal stack ra false (fun q member => uses q (List.mem_append_right _ member))
    simp [Evaluated,apply_eval,lhs,rhs,acc]
  case select width kind rd rn rm condition =>
    cases compiledLeft; cases compiledRight
    have uses := SPromote.PureSound.input_subsets summary _ _ summaryEq
    have lhs := read summary.uses left right environment equal stack rn false (fun q member => uses q (by simp only [List.mem_append]; exact Or.inl (Or.inl member)))
    have rhs := read summary.uses left right environment equal stack rm false (fun q member => uses q (by simp only [List.mem_append]; exact Or.inl (Or.inr member)))
    have flags := equal 32 (uses 32 (by simp))
    simp [Evaluated,apply_eval,lhs,rhs,flags]
  case bit width kind rd rn =>
    cases compiledLeft; cases compiledRight
    have uses := SPromote.PureSound.input_subsets summary _ _ summaryEq
    have value := read summary.uses left right environment equal stack rn false uses
    simp [Evaluated,apply_eval,value]
  all_goals contradiction

#print axioms action
end SClean.CompileDependencies
