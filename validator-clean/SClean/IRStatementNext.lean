import SClean.IREnvironment

/-! [inferred] Exhaustive statement advancement uses the five memory rows and
one generic pure row. Each branch preserves the actual interpreter relation.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — close statement coverage for relocated IR replay.
-/
namespace SClean.IRStatementNext
open Validator Showcase.FragmentV1 Lower.FragmentV1 IREnvironment
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem statement (a b : EntryInput) (sourcePool targetPool : Addr) (sourceMemory targetMemory : Mem)
    (facts : Facts a b sourcePool targetPool sourceMemory targetMemory) (source target next : Config)
    (origins : Origins a source) (related : IRRelation.Related a sourcePool targetPool source target)
    (statement : Stmt) (performed : performStmt lexerS3 source statement = .ok (.next next)) :
    ∃ final, performStmt lexerS3 target statement = .ok (.next final) ∧ IRRelation.Related a sourcePool targetPool next final ∧
      SafeTransition lexerS3 b target.state final.state ∧ ImmutablePreserved lexerS3 b target.state.mem final.state.mem := by
  cases statement with
  | load destination name index fieldName check =>
    exact IRFieldRows.load a b sourcePool targetPool source target next facts.program sourceMemory targetMemory
      facts.sourceContract facts.targetContract facts.same facts.sourcePools facts.targetPools origins related
      destination name fieldName index check performed
  | store name index fieldName expr check =>
    exact IRStoreRows.store a b sourcePool targetPool source target next facts.program sourceMemory targetMemory
      facts.sourceContract facts.targetContract facts.same facts.sourcePools facts.targetPools origins related
      name fieldName index expr check performed
  | checkAccess name index fields write check =>
    exact IRCheckRows.check_access a b sourcePool targetPool source target next facts.program facts.sourcePools origins related
      name index fields write check performed
  | loadLane destination name offset check =>
    exact IRLaneRows.load a b sourcePool targetPool source target next facts.program sourceMemory targetMemory
      facts.sourceContract facts.targetContract facts.same facts.sourcePools facts.targetPools origins related
      destination name offset check performed
  | storeLane name offset expr check =>
    exact IRLaneRows.store a b sourcePool targetPool source target next facts.program sourceMemory targetMemory
      facts.sourceContract facts.targetContract facts.same facts.sourcePools facts.targetPools origins related
      name offset expr check performed
  | _ => exact IRRelation.pure_statement_next a b sourcePool targetPool source target next related _ rfl performed

#print axioms statement
end SClean.IRStatementNext
