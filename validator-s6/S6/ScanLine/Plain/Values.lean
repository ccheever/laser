import S6.ScanLine.Plain.Syntax
import S6.ScanLine.CallScope

/-!
[inferred] Successful unsigned primitive operations preserve their source kind
and machine width. The results do not depend on function names or termination.
-- @ref LLP 0002.003.001#8-the-s6-pilot — generic primitive kind preservation.
-/
namespace S6.ScanLine.Plain
open Validator Validator.Showcase.FragmentV1 S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

theorem nat_ok (kind : unsignedKind k = true) : ValueOK (Val.nat k n) := ⟨kind,rfl⟩
theorem unsigned_false (kind : unsignedKind k = true) : k.signed = false := by cases k <;> simp_all [unsignedKind,IntTy.signed]

theorem checked_ok (kind : unsignedKind k = true) (run : checkedInt k n = .ok value) : ValueOK value := by
  unfold checkedInt at run
  split at run
  · cases run; exact ⟨kind,rfl⟩
  · cases run

theorem unary_value_ok (plain : ValueOK value) (run : unaryValue op value = .ok out) : ValueOK out := by
  cases value with
  | scalar kind raw =>
    cases raw <;> simp only [ValueOK] at plain
    all_goals try contradiction
    rename_i width bits
    obtain ⟨allowed,widthEq⟩ := plain
    subst width
    cases op <;> simp only [unaryValue] at run
    all_goals
      obtain ⟨n,_,checked⟩ := except_bind_ok run
      exact checked_ok allowed checked
  | bool flag => cases op <;> simp only [unaryValue] at run <;> cases run; trivial
  | _ => cases op <;> simp only [unaryValue] at run <;> cases run

theorem apply_unary_ok (operation : unaryOK action) (plain : ValueOK value)
    (run : applyUnary action value = .ok out) : ValueOK out := by
  cases action with
  | unary op => exact unary_value_ok plain run
  | cast kind =>
    simp only [applyUnary] at run
    obtain ⟨n,_,checked⟩ := except_bind_ok run
    exact checked_ok operation checked
  | unwrap =>
    cases value <;> simp only [applyUnary,unwrapValue] at run <;> try cases run
    all_goals split at run <;> cases run <;> exact ⟨rfl,rfl⟩
  | isNone => cases value <;> simp only [applyUnary,isNoneValue] at run <;> cases run <;> trivial
  | someSize =>
    cases value with
    | scalar kind raw =>
      cases kind <;> cases raw <;> simp only [applyUnary] at run <;> try cases run
      rename_i width bits
      cases width <;> cases run <;> trivial
    | _ => simp only [applyUnary] at run <;> cases run
  | tryU32 =>
    simp only [applyUnary] at run
    obtain ⟨n,_,same⟩ := except_bind_ok run
    cases same
    trivial
  | select field =>
    cases value <;> simp only [ValueOK] at plain
    all_goals try contradiction
    all_goals simp only [applyUnary,getField] at run
    all_goals cases run

theorem or_bits (kind : IntTy) (x y : BitVec kind.width.bits) :
    evalBinary .or .unsigned (.bits kind.width x) (.bits kind.width y) = .ok (.bits kind.width (x ||| y)) := by
  cases kind <;> rfl

def Yields (result : Surface.EvalM Val) : Prop := ∀ out, result = .ok out → ValueOK out

theorem yields_error : Yields (.error error) := by intro v h; cases h

theorem yields_pure (plain : ValueOK value) : Yields (pure value) := by intro v h; cases h; exact plain

theorem binary_scalar_yields (leftKind : unsignedKind k = true) (rightKind : unsignedKind k' = true) :
    Yields (checkedBinary op (.scalar k (.bits k.width x)) (.scalar k' (.bits k'.width y))) := by
  cases k <;> cases k' <;> simp only [unsignedKind] at leftKind rightKind
  all_goals try contradiction
  all_goals cases op
  all_goals dsimp only [checkedBinary,IntTy.signed,Value.asNat,lift,Except.mapError,
    Bind.bind,Except.bind,Pure.pure,Except.pure,or_bits]
  all_goals try simp only [or_bits .u8,or_bits .u32,or_bits .size,Except.mapError,Bind.bind,Except.bind,Pure.pure,Except.pure,Value.asNat]
  all_goals repeat' first
    | contradiction
    | exact yields_error
    | exact yields_pure (by trivial)
    | exact yields_pure ⟨rfl,rfl⟩
    | split

theorem binary_scalar_ok (leftKind : unsignedKind k = true) (rightKind : unsignedKind k' = true)
    (run : checkedBinary op (.scalar k (.bits k.width x)) (.scalar k' (.bits k'.width y)) = .ok out) : ValueOK out :=
  binary_scalar_yields leftKind rightKind out run

theorem binary_ok (left : ValueOK lhs) (right : ValueOK rhs) (run : checkedBinary op lhs rhs = .ok out) : ValueOK out := by
  cases lhs <;> cases rhs
  all_goals try {simp only [checkedBinary] at run; cases run}
  case bool.bool x y =>
    simp only [checkedBinary] at run
    split at run
    · cases run; trivial
    · split at run
      · cases run; trivial
      · cases run
  case scalar.scalar kind raw other otherRaw =>
    cases raw <;> cases otherRaw <;> simp only [ValueOK] at left right
    all_goals try contradiction
    obtain ⟨leftKind,leftWidth⟩ := left
    obtain ⟨rightKind,rightWidth⟩ := right
    subst leftWidth
    subst rightWidth
    exact binary_scalar_ok leftKind rightKind run

end S6.ScanLine.Plain
