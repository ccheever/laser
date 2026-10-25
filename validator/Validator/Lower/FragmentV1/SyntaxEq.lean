import Validator.Lower.FragmentV1.Interface

/-!
[inferred] Constructive equality for the frozen nested Expr syntax. Keeping it
here leaves the frozen IR untouched; the certificate's decision procedure can
compare source metadata as well as instructions.
-- @ref LLP 0002.003#34-producers — finite syntactic certificates use kernel decisions.
-/
namespace Validator.Lower.FragmentV1.Certificate
open Showcase.FragmentV1
mutual
 def exprDecEq : (a b : Expr) → Decidable (a = b)
  | .local a, .local b => by
    exact decidable_of_iff (a = b) (by simp only [Expr.local.injEq])
  | .lit a, .lit b => by
    exact decidable_of_iff (a = b) (by simp only [Expr.lit.injEq])
  | .len a, .len b => by
    exact decidable_of_iff (a = b) (by simp only [Expr.len.injEq])
  | .unary o s a, .unary q t b => by
    letI : Decidable (a = b) := exprDecEq a b
    exact decidable_of_iff (o = q ∧ s = t ∧ a = b) (by simp only [Expr.unary.injEq])
  | .binary o s a b, .binary q t c d => by
    letI : Decidable (a = c) := exprDecEq a c
    letI : Decidable (b = d) := exprDecEq b d
    exact decidable_of_iff (o = q ∧ s = t ∧ a = c ∧ b = d) (by simp only [Expr.binary.injEq])
  | .andThen a b, .andThen c d => by
    letI : Decidable (a = c) := exprDecEq a c
    letI : Decidable (b = d) := exprDecEq b d
    exact decidable_of_iff (a = c ∧ b = d) (by simp only [Expr.andThen.injEq])
  | .orElse a b, .orElse c d => by
    letI : Decidable (a = c) := exprDecEq a c
    letI : Decidable (b = d) := exprDecEq b d
    exact decidable_of_iff (a = c ∧ b = d) (by simp only [Expr.orElse.injEq])
  | .boolNot a, .boolNot b => by
    letI : Decidable (a = b) := exprDecEq a b
    exact decidable_of_iff (a = b) (by simp only [Expr.boolNot.injEq])
  | .cast w s a, .cast v t b => by
    letI : Decidable (a = b) := exprDecEq a b
    exact decidable_of_iff (w = v ∧ s = t ∧ a = b) (by simp only [Expr.cast.injEq])
  | .inRange s a lo hi, .inRange t b low high => by
    letI : Decidable (a = b) := exprDecEq a b
    exact decidable_of_iff (s = t ∧ a = b ∧ lo = low ∧ hi = high) (by simp only [Expr.inRange.injEq])
  | .safe o s a b lo hi, .safe q t c d low high => by
    letI : Decidable (a = c) := exprDecEq a c
    letI : Decidable (b = d) := exprDecEq b d
    exact decidable_of_iff (o = q ∧ s = t ∧ a = c ∧ b = d ∧ lo = low ∧ hi = high) (by simp only [Expr.safe.injEq])
  | .lane o xs, .lane q ys => by
    letI : Decidable (xs = ys) := exprListDecEq xs ys
    exact decidable_of_iff (o = q ∧ xs = ys) (by simp only [Expr.lane.injEq])
  | .local _, .lit _
  | .local _, .len _
  | .local _, .unary _ _ _
  | .local _, .binary _ _ _ _
  | .local _, .andThen _ _
  | .local _, .orElse _ _
  | .local _, .boolNot _
  | .local _, .cast _ _ _
  | .local _, .inRange _ _ _ _
  | .local _, .safe _ _ _ _ _ _
  | .local _, .lane _ _ => isFalse (by intro h; cases h)
  | .lit _, .local _
  | .lit _, .len _
  | .lit _, .unary _ _ _
  | .lit _, .binary _ _ _ _
  | .lit _, .andThen _ _
  | .lit _, .orElse _ _
  | .lit _, .boolNot _
  | .lit _, .cast _ _ _
  | .lit _, .inRange _ _ _ _
  | .lit _, .safe _ _ _ _ _ _
  | .lit _, .lane _ _ => isFalse (by intro h; cases h)
  | .len _, .local _
  | .len _, .lit _
  | .len _, .unary _ _ _
  | .len _, .binary _ _ _ _
  | .len _, .andThen _ _
  | .len _, .orElse _ _
  | .len _, .boolNot _
  | .len _, .cast _ _ _
  | .len _, .inRange _ _ _ _
  | .len _, .safe _ _ _ _ _ _
  | .len _, .lane _ _ => isFalse (by intro h; cases h)
  | .unary _ _ _, .local _
  | .unary _ _ _, .lit _
  | .unary _ _ _, .len _
  | .unary _ _ _, .binary _ _ _ _
  | .unary _ _ _, .andThen _ _
  | .unary _ _ _, .orElse _ _
  | .unary _ _ _, .boolNot _
  | .unary _ _ _, .cast _ _ _
  | .unary _ _ _, .inRange _ _ _ _
  | .unary _ _ _, .safe _ _ _ _ _ _
  | .unary _ _ _, .lane _ _ => isFalse (by intro h; cases h)
  | .binary _ _ _ _, .local _
  | .binary _ _ _ _, .lit _
  | .binary _ _ _ _, .len _
  | .binary _ _ _ _, .unary _ _ _
  | .binary _ _ _ _, .andThen _ _
  | .binary _ _ _ _, .orElse _ _
  | .binary _ _ _ _, .boolNot _
  | .binary _ _ _ _, .cast _ _ _
  | .binary _ _ _ _, .inRange _ _ _ _
  | .binary _ _ _ _, .safe _ _ _ _ _ _
  | .binary _ _ _ _, .lane _ _ => isFalse (by intro h; cases h)
  | .andThen _ _, .local _
  | .andThen _ _, .lit _
  | .andThen _ _, .len _
  | .andThen _ _, .unary _ _ _
  | .andThen _ _, .binary _ _ _ _
  | .andThen _ _, .orElse _ _
  | .andThen _ _, .boolNot _
  | .andThen _ _, .cast _ _ _
  | .andThen _ _, .inRange _ _ _ _
  | .andThen _ _, .safe _ _ _ _ _ _
  | .andThen _ _, .lane _ _ => isFalse (by intro h; cases h)
  | .orElse _ _, .local _
  | .orElse _ _, .lit _
  | .orElse _ _, .len _
  | .orElse _ _, .unary _ _ _
  | .orElse _ _, .binary _ _ _ _
  | .orElse _ _, .andThen _ _
  | .orElse _ _, .boolNot _
  | .orElse _ _, .cast _ _ _
  | .orElse _ _, .inRange _ _ _ _
  | .orElse _ _, .safe _ _ _ _ _ _
  | .orElse _ _, .lane _ _ => isFalse (by intro h; cases h)
  | .boolNot _, .local _
  | .boolNot _, .lit _
  | .boolNot _, .len _
  | .boolNot _, .unary _ _ _
  | .boolNot _, .binary _ _ _ _
  | .boolNot _, .andThen _ _
  | .boolNot _, .orElse _ _
  | .boolNot _, .cast _ _ _
  | .boolNot _, .inRange _ _ _ _
  | .boolNot _, .safe _ _ _ _ _ _
  | .boolNot _, .lane _ _ => isFalse (by intro h; cases h)
  | .cast _ _ _, .local _
  | .cast _ _ _, .lit _
  | .cast _ _ _, .len _
  | .cast _ _ _, .unary _ _ _
  | .cast _ _ _, .binary _ _ _ _
  | .cast _ _ _, .andThen _ _
  | .cast _ _ _, .orElse _ _
  | .cast _ _ _, .boolNot _
  | .cast _ _ _, .inRange _ _ _ _
  | .cast _ _ _, .safe _ _ _ _ _ _
  | .cast _ _ _, .lane _ _ => isFalse (by intro h; cases h)
  | .inRange _ _ _ _, .local _
  | .inRange _ _ _ _, .lit _
  | .inRange _ _ _ _, .len _
  | .inRange _ _ _ _, .unary _ _ _
  | .inRange _ _ _ _, .binary _ _ _ _
  | .inRange _ _ _ _, .andThen _ _
  | .inRange _ _ _ _, .orElse _ _
  | .inRange _ _ _ _, .boolNot _
  | .inRange _ _ _ _, .cast _ _ _
  | .inRange _ _ _ _, .safe _ _ _ _ _ _
  | .inRange _ _ _ _, .lane _ _ => isFalse (by intro h; cases h)
  | .safe _ _ _ _ _ _, .local _
  | .safe _ _ _ _ _ _, .lit _
  | .safe _ _ _ _ _ _, .len _
  | .safe _ _ _ _ _ _, .unary _ _ _
  | .safe _ _ _ _ _ _, .binary _ _ _ _
  | .safe _ _ _ _ _ _, .andThen _ _
  | .safe _ _ _ _ _ _, .orElse _ _
  | .safe _ _ _ _ _ _, .boolNot _
  | .safe _ _ _ _ _ _, .cast _ _ _
  | .safe _ _ _ _ _ _, .inRange _ _ _ _
  | .safe _ _ _ _ _ _, .lane _ _ => isFalse (by intro h; cases h)
  | .lane _ _, .local _
  | .lane _ _, .lit _
  | .lane _ _, .len _
  | .lane _ _, .unary _ _ _
  | .lane _ _, .binary _ _ _ _
  | .lane _ _, .andThen _ _
  | .lane _ _, .orElse _ _
  | .lane _ _, .boolNot _
  | .lane _ _, .cast _ _ _
  | .lane _ _, .inRange _ _ _ _
  | .lane _ _, .safe _ _ _ _ _ _ => isFalse (by intro h; cases h)
 termination_by a b => sizeOf a
 def exprListDecEq : (a b : List Expr) → Decidable (a = b)
  | [], [] => isTrue rfl
  | [], _ :: _ => isFalse (by intro h; cases h)
  | _ :: _, [] => isFalse (by intro h; cases h)
  | x :: xs, y :: ys => by
    letI : Decidable (x = y) := exprDecEq x y
    letI : Decidable (xs = ys) := exprListDecEq xs ys
    exact decidable_of_iff (x = y ∧ xs = ys) (by simp only [List.cons.injEq])
 termination_by a b => sizeOf a
end
instance : DecidableEq Expr := exprDecEq
deriving instance DecidableEq for Fact
deriving instance DecidableEq for CallArg
deriving instance DecidableEq for Clause
deriving instance DecidableEq for LoopAnn
deriving instance DecidableEq for Stmt
deriving instance DecidableEq for ControlPoint
deriving instance DecidableEq for CodeBoundary
deriving instance DecidableEq for NodeBoundary
deriving instance DecidableEq for CallBoundary
end Validator.Lower.FragmentV1.Certificate
