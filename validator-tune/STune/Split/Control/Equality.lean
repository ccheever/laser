import STune.Symbolic

/-!
[inferred] The recipe checker uses the existing derived Boolean equality.
These kernel proofs connect that exact computation to propositional equality;
no equality test or instruction semantics is replaced.
-- @ref LLP 0002.003#34-producers — interpret successful syntactic address comparisons.
-/
namespace STune.Split.Control
open Validator Arm64 SClean.Expressions

deriving instance ReflBEq, LawfulBEq for Arm64.Width
deriving instance ReflBEq, LawfulBEq for Arm64.Size
deriving instance ReflBEq, LawfulBEq for Arm64.Shift
deriving instance ReflBEq, LawfulBEq for Arm64.Extend
deriving instance ReflBEq, LawfulBEq for Arm64.Logic
deriving instance ReflBEq, LawfulBEq for Arm64.MoveWide
deriving instance ReflBEq, LawfulBEq for Arm64.Select
deriving instance ReflBEq, LawfulBEq for Arm64.BitOp
deriving instance ReflBEq, LawfulBEq for Variable
deriving instance ReflBEq, LawfulBEq for Operation
deriving instance ReflBEq, LawfulBEq for Term

end STune.Split.Control
