import STune.Symbolic

/-!
[inferred] The expression checker uses the existing structural Boolean
equalities. Their lawfulness connects accepted address comparisons to actual
term equality; no checker Boolean is treated as an unproved proposition.
-- @ref LLP 0002.003#34-producers — justify structural address comparisons used by the memory replay.
-/
namespace STune.Split.Memory.Equality
open Validator
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false

instance widthRefl : ReflBEq Arm64.Width where
  rfl := by deriving_ReflEq_tactic
instance width : LawfulBEq Arm64.Width := LawfulBEq.mk (by deriving_LawfulEq_tactic)
instance shiftRefl : ReflBEq Arm64.Shift where
  rfl := by deriving_ReflEq_tactic
instance shift : LawfulBEq Arm64.Shift := LawfulBEq.mk (by deriving_LawfulEq_tactic)
instance extendRefl : ReflBEq Arm64.Extend where
  rfl := by deriving_ReflEq_tactic
instance extend : LawfulBEq Arm64.Extend := LawfulBEq.mk (by deriving_LawfulEq_tactic)
instance logicRefl : ReflBEq Arm64.Logic where
  rfl := by deriving_ReflEq_tactic
instance logic : LawfulBEq Arm64.Logic := LawfulBEq.mk (by deriving_LawfulEq_tactic)
instance moveRefl : ReflBEq Arm64.MoveWide where
  rfl := by deriving_ReflEq_tactic
instance move : LawfulBEq Arm64.MoveWide := LawfulBEq.mk (by deriving_LawfulEq_tactic)
instance bitRefl : ReflBEq Arm64.BitOp where
  rfl := by deriving_ReflEq_tactic
instance bit : LawfulBEq Arm64.BitOp := LawfulBEq.mk (by deriving_LawfulEq_tactic)
instance selectRefl : ReflBEq Arm64.Select where
  rfl := by deriving_ReflEq_tactic
instance select : LawfulBEq Arm64.Select := LawfulBEq.mk (by deriving_LawfulEq_tactic)
instance sizeRefl : ReflBEq Arm64.Size where
  rfl := by deriving_ReflEq_tactic
instance size : LawfulBEq Arm64.Size := LawfulBEq.mk (by deriving_LawfulEq_tactic)
instance operationRefl : ReflBEq SClean.Expressions.Operation where
  rfl := by deriving_ReflEq_tactic
instance operation : LawfulBEq SClean.Expressions.Operation := LawfulBEq.mk (by deriving_LawfulEq_tactic)
instance variableEqualityRefl : ReflBEq SClean.Expressions.Variable where
  rfl := by deriving_ReflEq_tactic
instance variableEquality : LawfulBEq SClean.Expressions.Variable := LawfulBEq.mk (by deriving_LawfulEq_tactic)
instance termEqualityRefl : ReflBEq SClean.Expressions.Term where
  rfl := by deriving_ReflEq_tactic
instance termEquality : LawfulBEq SClean.Expressions.Term := LawfulBEq.mk (by deriving_LawfulEq_tactic)

#print axioms termEquality
end STune.Split.Memory.Equality
