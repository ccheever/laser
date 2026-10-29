import STune.Split.Values.Replay

-- @ref LLP 0002.003#34-producers — structural Boolean equality has a proved logical meaning.
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions

deriving instance ReflBEq for Arm64.Size
deriving instance LawfulBEq for Arm64.Size
deriving instance ReflBEq for Arm64.Width
deriving instance LawfulBEq for Arm64.Width
deriving instance ReflBEq for Arm64.Shift
deriving instance LawfulBEq for Arm64.Shift
deriving instance ReflBEq for Arm64.Extend
deriving instance LawfulBEq for Arm64.Extend
deriving instance ReflBEq for Arm64.MoveWide
deriving instance LawfulBEq for Arm64.MoveWide
deriving instance ReflBEq for Arm64.Logic
deriving instance LawfulBEq for Arm64.Logic
deriving instance ReflBEq for Arm64.Select
deriving instance LawfulBEq for Arm64.Select
deriving instance ReflBEq for Arm64.BitOp
deriving instance LawfulBEq for Arm64.BitOp
deriving instance ReflBEq for SClean.Expressions.Operation
deriving instance LawfulBEq for SClean.Expressions.Operation
deriving instance ReflBEq for SClean.Expressions.Variable
deriving instance LawfulBEq for SClean.Expressions.Variable
deriving instance ReflBEq for SClean.Expressions.Term
deriving instance LawfulBEq for SClean.Expressions.Term

end STune.Split.Values
