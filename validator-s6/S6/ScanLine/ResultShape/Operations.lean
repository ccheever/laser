import S6.ScanLine.ResultShape.Syntax

/-!
[inferred] Successful generic source operations establish their value shape.
-- @ref LLP 0002.003.001#8-the-s6-pilot — recover source constructors independently of flattened returns.
-/
namespace S6.ScanLine.ResultShape
open Validator.Showcase.FragmentV1 S6.Surface
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
variable {m : Machine} {result : Surface.EvalM Val}

theorem checked_integer_shape (run : checkedInt k n = .ok v) : (Tag.integer k).holds v := by
  unfold checkedInt at run
  split at run
  · cases run; exact ⟨rfl,rfl⟩
  · cases run

theorem unary_shape (operation : UnaryShape action tag) (run : applyUnary action v = .ok out) : tag.holds out := by
  cases operation with
  | any => trivial
  | someSize =>
    cases v with
    | scalar k raw =>
      cases k <;> cases raw <;> simp only [applyUnary] at run <;> try cases run
      rename_i width value
      cases width <;> cases run <;> trivial
    | _ => simp only [applyUnary] at run <;> cases run
  | isNone => cases v <;> simp only [applyUnary,isNoneValue] at run <;> cases run <;> trivial
  | cast =>
    rename_i kind
    simp only [applyUnary] at run
    cases integer : v.asInt with
    | error error => simp [integer,Bind.bind,Except.bind] at run
    | ok n =>
      have checked : checkedInt kind n = .ok out := by simpa only [integer,Bind.bind,Except.bind] using run
      exact checked_integer_shape checked

def Yields (tag : Tag) (result : Surface.EvalM Val) : Prop := ∀ out, result = .ok out → tag.holds out

theorem yields_error : Yields tag (.error error) := by intro out h; cases h

theorem yields_bind (tail : ∀ value, Yields tag (next value)) : Yields tag (first >>= next) := by
  cases first with
  | error e => exact yields_error
  | ok value => exact tail value

theorem signed_boolean (operation : booleanOp op) : Yields .boolean (signedBinary op kind x y) := by
  intro out run
  cases op <;> simp only [booleanOp] at operation
  all_goals try contradiction
  all_goals simp only [signedBinary] at run
  all_goals cases run <;> trivial

theorem checked_boolean (operation : booleanOp op) : Yields .boolean (checkedBinary op lhs rhs) := by
  cases lhs <;> cases rhs
  all_goals try exact yields_error
  case bool.bool x y =>
    dsimp only [checkedBinary]
    split
    · intro out same; cases same; trivial
    · split
      · intro out same; cases same; trivial
      · exact yields_error
  case scalar.scalar kind x other y =>
    dsimp only [checkedBinary]
    split
    · split
      · exact yields_error
      · apply yields_bind
        intro xv
        apply yields_bind
        intro yv
        simpa only [bind_pure] using (signed_boolean (kind := kind) (x := xv) (y := yv) operation)
    · apply yields_bind
      intro xn
      apply yields_bind
      intro yn
      split
      · exact yields_error
      · intro out same
        cases op <;> simp only [booleanOp] at operation
        all_goals try contradiction
        all_goals cases same <;> trivial

theorem binary_shape (operation : BinaryShape op tag) (run : checkedBinary op lhs rhs = .ok out) : tag.holds out := by
  cases operation with
  | any => trivial
  | boolean operation => exact checked_boolean operation out run

theorem binary_bool_literal (operation : BinaryShape op tag) : tag.holds (.bool value) := by
  cases operation <;> trivial

def SafeMachine (root : Tag) (m : Machine) : Prop := Safe root m.control m.stack

theorem accept_any (stack : ExprStack root mode .any m.stack) : SafeMachine root (m.accept result) := by
  cases result with
  | error e => exact .failed
  | ok v => exact .value (tag := .any) True.intro stack

theorem accept_shape (stack : ExprStack root mode tag m.stack)
    (typed : ∀ v, result = .ok v → tag.holds v) : SafeMachine root (m.accept result) := by
  cases result with
  | error e => exact .failed
  | ok v => exact .value (tag := tag) (typed v rfl) stack

end S6.ScanLine.ResultShape
