import STune.Symbolic

/-! [inferred] The executable replay uses the existing derived Boolean
comparisons. Their ordinary structural equality laws are proved locally
before interpreting a successful address comparison as a term equality.
-- @ref LLP 0002.003#34-producers — give finite syntactic comparisons their mathematical meaning.
-/
namespace STune.Split.Safety
open Validator Arm64 SClean.Expressions

deriving instance ReflBEq, LawfulBEq for Width
deriving instance ReflBEq, LawfulBEq for Shift
deriving instance ReflBEq, LawfulBEq for Extend
deriving instance ReflBEq, LawfulBEq for Logic
deriving instance ReflBEq, LawfulBEq for MoveWide
deriving instance ReflBEq, LawfulBEq for Select
deriving instance ReflBEq, LawfulBEq for BitOp
deriving instance ReflBEq, LawfulBEq for Size
deriving instance ReflBEq, LawfulBEq for Operation
deriving instance ReflBEq, LawfulBEq for Variable
deriving instance ReflBEq, LawfulBEq for Term

end STune.Split.Safety
