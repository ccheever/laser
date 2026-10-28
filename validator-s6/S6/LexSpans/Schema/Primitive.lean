import S6.LexSpans.Schema.Syntax
import S6.ScanLine.CallScope

/-!
[inferred] Successful unsigned primitive operations preserve their source kind
and machine width. The results do not depend on function names or termination.
-- @ref LLP 0002.003.001#8-the-s6-pilot — generic primitive kind preservation.
-/
namespace S6.LexSpans.Schema
open Validator Validator.Showcase.FragmentV1 S6.Surface S6.Pilot S6.ScanLine
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

theorem nat_ok (_kind : unsignedKind k = true) : ValueOK (Val.nat k n) := rfl

def Yields (result : Surface.EvalM Val) : Prop := ∀ out, result = .ok out → ValueOK out

theorem yields_error : Yields (.error error) := by intro v h; cases h

theorem yields_pure (plain : ValueOK value) : Yields (pure value) := by intro v h; cases h; exact plain

theorem yields_bind (first : Surface.EvalM α) (next : α → Surface.EvalM Val)
    (good : ∀ value, Yields (next value)) : Yields (first >>= next) := by
  intro out run
  obtain ⟨value,_,after_⟩ := except_bind_ok run
  exact good value out after_

theorem yields_checked : Yields (checkedInt kind n) := by
  intro out run
  unfold checkedInt at run
  split at run <;> cases run
  rfl

theorem checked_ok (_kind : unsignedKind k = true) (run : checkedInt k n = .ok value) : ValueOK value :=
  yields_checked value run

theorem get_field_ok (plain : ValueOK record) (read : getField record field = .ok value) : ValueOK value := by
  cases record with
  | record fields =>
    simp only [ValueOK] at plain
    cases found : fields.find? (·.1 == field) with
    | none => simp [getField,found,Surface.lift,Except.mapError,Option.toExcept] at read
    | some pair =>
      have known := plain pair (List.mem_of_find?_eq_some found)
      simp only [getField,found,Option.map,Option.toExcept,Surface.lift,Except.mapError] at read
      cases read
      exact deep_iff_value.mp known.2.2
  | _ => simp only [getField] at read; cases read

theorem get_field_type (plain : ValueOK record) (read : getField record field = .ok value) : FieldType field value := by
  cases record with
  | record fields =>
    cases found : fields.find? (·.1 == field) with
    | none => simp [getField,found,Surface.lift,Except.mapError,Option.toExcept] at read
    | some pair =>
      have known := plain pair (List.mem_of_find?_eq_some found)
      have named : pair.1 = field := by simpa using List.find?_some found
      simp only [getField,found,Option.map,Option.toExcept,Surface.lift,Except.mapError] at read
      cases read
      exact named ▸ known.2.1
  | _ => simp only [getField] at read; cases read

theorem binary_size (size : SizeValue lhs) (operation : op = .add ∨ op = .sub)
    (run : checkedBinary op lhs rhs = .ok out) : SizeValue out := by
  obtain ⟨bits,rfl⟩ := size
  cases rhs with
  | scalar kind raw =>
    simp only [checkedBinary,IntTy.signed,Bool.false_eq_true,↓reduceIte] at run
    obtain ⟨xn,_,run⟩ := except_bind_ok run
    obtain ⟨yn,_,run⟩ := except_bind_ok run
    rcases operation with rfl | rfl
    all_goals dsimp only at run
    all_goals repeat' first
      | (solve | cases run)
      | (solve | cases run; exact ⟨_,rfl⟩)
      | split at run
  | _ => simp only [checkedBinary] at run; cases run

theorem signed_yields : Yields (signedBinary op kind x y) := by
  cases op <;> simp only [signedBinary]
  all_goals repeat' first
    | exact yields_checked
    | exact yields_pure (by first | trivial | rfl)
    | exact yields_error
    | split

theorem binary_scalar_yields (k k' : IntTy) (x : BitVec k.width.bits) (y : BitVec k'.width.bits) :
    Yields (checkedBinary op (.scalar k (.bits k.width x)) (.scalar k' (.bits k'.width y))) := by
  cases k <;> cases k' <;> cases op
  all_goals simp only [checkedBinary,IntTy.signed,Value.asNat,lift,Except.mapError,
    Bind.bind,Except.bind,Pure.pure,Except.pure]
  all_goals try simp only [ScanLine.Plain.or_bits .u8,ScanLine.Plain.or_bits .u32,
    ScanLine.Plain.or_bits .size,ScanLine.Plain.or_bits .i53,ScanLine.Plain.or_bits .i64]
  all_goals repeat' first
    | exact yields_error
    | exact yields_pure (by first | trivial | rfl)
    | exact yields_checked
    | exact signed_yields
    | (apply yields_bind; intro)
    | split

theorem binary_yields (left : ValueOK lhs) (right : ValueOK rhs) : Yields (checkedBinary op lhs rhs) := by
  cases lhs <;> cases rhs
  all_goals try {simp only [checkedBinary]; exact yields_error}
  case bool.bool x y =>
    simp only [checkedBinary]
    repeat' first | exact yields_error | exact yields_pure True.intro | split
  case scalar.scalar kind raw other otherRaw =>
    cases raw <;> cases otherRaw <;> simp only [ValueOK] at left right
    all_goals try contradiction
    subst left
    subst right
    exact binary_scalar_yields _ _ _ _

theorem binary_ok (left : ValueOK lhs) (right : ValueOK rhs)
    (run : checkedBinary op lhs rhs = .ok out) : ValueOK out := binary_yields left right out run

theorem unary_yields : Yields (unaryValue op value) := by
  cases value <;> cases op <;> unfold unaryValue
  all_goals repeat' first
    | exact yields_error
    | exact yields_pure (by first | trivial | rfl)
    | exact yields_checked
    | (apply yields_bind; intro)
    | split

theorem apply_unary_ok (_operation : unaryOK action) (plain : ValueOK value)
    (run : applyUnary action value = .ok out) : ValueOK out := by
  cases action with
  | select field => exact get_field_ok plain run
  | unary op => exact unary_yields out run
  | cast kind =>
    obtain ⟨n,_,checked⟩ := except_bind_ok run
    exact yields_checked out checked
  | unwrap =>
    cases value <;> simp only [applyUnary,unwrapValue] at run <;> try cases run
    all_goals split at run <;> cases run <;> rfl
  | isNone => cases value <;> simp only [applyUnary,isNoneValue] at run <;> cases run <;> trivial
  | someSize =>
    cases value with
    | scalar kind raw =>
      cases kind <;> cases raw <;> simp only [applyUnary] at run <;> try cases run
      rename_i width bits
      cases width <;> cases run <;> trivial
    | _ => simp only [applyUnary] at run <;> cases run
  | tryU32 =>
    obtain ⟨n,_,same⟩ := except_bind_ok run
    cases same
    trivial

end S6.LexSpans.Schema
